from __future__ import annotations

import contextlib
import datetime as dt
import json
import os
import random
import shutil
import sqlite3
import subprocess
import time
import urllib.request
import webbrowser
from pathlib import Path
from typing import Any

from PIL import Image

from . import backends
from .config import load_config
from .database import connect, upsert_artwork
from .logging import log
from .paths import AppPaths
from .providers import ClevelandProvider
from .renderer import detect_display, render
from .selection import is_compatible

MAX_DOWNLOAD_BYTES = 100 * 1024 * 1024


def low_priority() -> None:
    with contextlib.suppress(OSError):
        os.nice(10)
    if shutil.which("ionice"):
        subprocess.run(
            ["ionice", "-c", "3", "-p", str(os.getpid())],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            check=False,
        )


def selection_policy(config: dict[str, Any]) -> tuple[float, float]:
    width, height = detect_display(config)
    ratio = width / height
    maximum = float(config["selection"]["max_crop_percent"]) / 100.0
    return ratio, maximum


def bootstrap(paths: AppPaths, count: int, max_gb: float | None = None) -> None:
    low_priority()
    config = load_config(paths)
    connection = connect(paths)
    provider = ClevelandProvider()
    ratio, maximum = selection_policy(config)
    max_bytes = int((max_gb or float(config["download"]["max_gb"])) * 1024**3)
    minimum_edge = int(config["selection"]["min_source_long_edge"])
    desired = max(1, count)

    compatible_local = _compatible_rows(connection, ratio, maximum, downloaded=True)
    if len(compatible_local) >= desired:
        log(paths.log_file, f"Library already contains {len(compatible_local)} compatible paintings.")
        return

    log(
        paths.log_file,
        f"Building {desired} compatible paintings; maximum crop "
        f"{maximum * 100:.1f}%, disk ceiling {max_bytes / 1024**3:.1f} GiB.",
    )

    known = {row["key"] for row in connection.execute("SELECT key FROM artworks")}
    catalog_target = max(desired * 3, desired + 300)
    accepted = len(_compatible_rows(connection, ratio, maximum, downloaded=False))
    skip = 0
    total: int | None = None

    for highlight in (True, False):
        if accepted >= catalog_target:
            break
        if highlight:
            pages = [(0, True)]
        else:
            pages = []
            while accepted < catalog_target and (total is None or skip < total):
                pages.append((skip, False))
                skip += 1000
                if len(pages) >= 20:
                    break

        for offset, highlighted in pages:
            records, reported_total = provider.fetch_page(
                skip=offset,
                limit=1000,
                target_ratio=ratio,
                maximum_crop_fraction=maximum,
                highlight=highlighted,
            )
            total = reported_total if not highlighted else total
            random.shuffle(records)
            inserted = 0
            for artwork in records:
                if artwork["key"] in known:
                    continue
                upsert_artwork(connection, artwork)
                known.add(artwork["key"])
                inserted += 1
            connection.commit()
            accepted = len(_compatible_rows(connection, ratio, maximum, downloaded=False))
            log(paths.log_file, f"Metadata offset {offset}: inserted {inserted}, compatible {accepted}.")
            provider.polite_delay(0.35)
            if accepted >= catalog_target:
                break

    current = len(_compatible_rows(connection, ratio, maximum, downloaded=True))
    needed = desired - current
    candidates = _compatible_rows(connection, ratio, maximum, downloaded=False)
    candidates = [row for row in candidates if not row["local_path"] and not row["excluded"]]
    random.shuffle(candidates)
    candidates.sort(key=lambda row: int(row["is_highlight"]), reverse=True)

    success = 0
    attempted = 0
    for row in candidates:
        if success >= needed:
            break
        if _library_bytes(connection) >= max_bytes:
            log(paths.log_file, "Disk ceiling reached; stopping.")
            break
        attempted += 1
        try:
            _download(paths, connection, row, minimum_edge)
            success += 1
        except Exception as exc:
            connection.execute(
                "UPDATE artworks SET broken=1, error=? WHERE key=?",
                (str(exc), row["key"]),
            )
            connection.commit()
            log(paths.log_file, f"Skipped {row['title']}: {exc}", error=True)
        if attempted % 5 == 0 or success == needed:
            log(
                paths.log_file,
                f"Compatible downloaded {current + success}/{desired}; "
                f"disk {_library_bytes(connection) / 1024**3:.2f} GiB.",
            )
        time.sleep(float(config["download"]["request_delay_seconds"]))


def _download(
    paths: AppPaths,
    connection: sqlite3.Connection,
    row: sqlite3.Row,
    minimum_edge: int,
) -> Path:
    filename = f"{row['source']}-{row['source_id']}.jpg"
    target = paths.originals_dir / filename
    partial = target.with_suffix(".part")
    request = urllib.request.Request(
        row["image_url"],
        headers={"User-Agent": "OpenCanvas/0.1"},
    )
    with urllib.request.urlopen(request, timeout=90) as response:
        data = response.read(MAX_DOWNLOAD_BYTES + 1)
    if len(data) > MAX_DOWNLOAD_BYTES:
        raise ValueError("Image exceeds 100 MiB")
    partial.write_bytes(data)
    with Image.open(partial) as image:
        image.verify()
    with Image.open(partial) as image:
        width, height = image.size
    if max(width, height) < minimum_edge:
        partial.unlink(missing_ok=True)
        raise ValueError(f"Image is only {width}×{height}")
    partial.replace(target)
    connection.execute(
        """
        UPDATE artworks SET local_path=?, source_width=?, source_height=?,
            file_bytes=?, downloaded_at=?, broken=0, error=NULL
        WHERE key=?
        """,
        (
            str(target), width, height, target.stat().st_size,
            dt.datetime.now().isoformat(timespec="seconds"), row["key"],
        ),
    )
    connection.commit()
    return target


def apply(paths: AppPaths, *, force: bool = False) -> sqlite3.Row:
    config = load_config(paths)
    connection = connect(paths)
    state = _load_state(paths)
    today = dt.date.today().isoformat()
    artwork = None

    if not force and state.get("date") == today and state.get("current_key"):
        artwork = connection.execute(
            "SELECT * FROM artworks WHERE key=? AND excluded=0",
            (state["current_key"],),
        ).fetchone()
        if artwork and not _row_usable(artwork, config):
            artwork = None

    if artwork is None:
        artwork = _choose(connection, state, config)
        state["date"] = today
        state["current_key"] = artwork["key"]
        history = [key for key in state.get("history", []) if key != artwork["key"]]
        history.append(artwork["key"])
        state["history"] = history[-int(config["selection"]["history_size"]):]

    rendered = paths.rendered_dir / f"{artwork['source']}-{artwork['source_id']}.jpg"
    render(Path(artwork["local_path"]), rendered, artwork, config)
    _replace_symlink(paths.current_file, rendered)
    state["current_rendered"] = str(rendered)
    _save_state(paths, state)

    connection.execute(
        "UPDATE artworks SET last_used=?, use_count=use_count+1 WHERE key=?",
        (dt.datetime.now().isoformat(timespec="seconds"), artwork["key"]),
    )
    connection.commit()

    backend = backends.apply_wallpaper(rendered, config)
    _notify(artwork, config)
    log(paths.log_file, f"Applied via {backend}: {artwork['title']} — {artwork['artist']}")
    return artwork


def rerender(paths: AppPaths) -> sqlite3.Row:
    config = load_config(paths)
    connection = connect(paths)
    state = _load_state(paths)
    key = state.get("current_key")
    if not key:
        raise RuntimeError("No current painting is recorded")
    artwork = connection.execute("SELECT * FROM artworks WHERE key=?", (key,)).fetchone()
    if not artwork or not _row_usable(artwork, config):
        raise RuntimeError("The current painting is unavailable or incompatible")
    rendered = paths.rendered_dir / f"{artwork['source']}-{artwork['source_id']}.jpg"
    render(Path(artwork["local_path"]), rendered, artwork, config)
    _replace_symlink(paths.current_file, rendered)
    state["current_rendered"] = str(rendered)
    _save_state(paths, state)
    backend = backends.apply_wallpaper(rendered, config)
    log(paths.log_file, f"Re-rendered via {backend}: {artwork['title']}")
    return artwork


def current(paths: AppPaths, *, open_page: bool = False) -> sqlite3.Row | None:
    state = _load_state(paths)
    key = state.get("current_key")
    if not key:
        return None
    connection = connect(paths)
    row = connection.execute("SELECT * FROM artworks WHERE key=?", (key,)).fetchone()
    if row and open_page and row["object_url"]:
        webbrowser.open(row["object_url"])
    return row


def reject_current(paths: AppPaths) -> str:
    row = current(paths)
    if not row:
        raise RuntimeError("No current painting is recorded")
    connection = connect(paths)
    connection.execute("UPDATE artworks SET excluded=1 WHERE key=?", (row["key"],))
    connection.commit()
    apply(paths, force=True)
    return row["key"]


def stats(paths: AppPaths) -> dict[str, Any]:
    config = load_config(paths)
    connection = connect(paths)
    ratio, maximum = selection_policy(config)
    downloaded = list(connection.execute(
        "SELECT * FROM artworks WHERE local_path IS NOT NULL AND broken=0 AND excluded=0"
    ))
    return {
        "catalog": connection.execute("SELECT COUNT(*) FROM artworks").fetchone()[0],
        "downloaded": len(downloaded),
        "compatible": sum(1 for row in downloaded if is_compatible(row, ratio, maximum)),
        "excluded": connection.execute("SELECT COUNT(*) FROM artworks WHERE excluded=1").fetchone()[0],
        "broken": connection.execute("SELECT COUNT(*) FROM artworks WHERE broken=1").fetchone()[0],
        "bytes": _library_bytes(connection),
    }


def cleanup(paths: AppPaths, keep_rendered: int = 14) -> int:
    files = sorted(paths.rendered_dir.glob("*.jpg"), key=lambda path: path.stat().st_mtime, reverse=True)
    current_target = paths.current_file.resolve() if paths.current_file.exists() else None
    removed = 0
    for file in files[max(1, keep_rendered):]:
        if current_target and file.resolve() == current_target:
            continue
        file.unlink(missing_ok=True)
        removed += 1
    for partial in paths.originals_dir.glob("*.part"):
        if time.time() - partial.stat().st_mtime > 86400:
            partial.unlink(missing_ok=True)
            removed += 1
    return removed


def doctor(paths: AppPaths) -> dict[str, Any]:
    config = load_config(paths)
    width, height = detect_display(config)
    return {
        "python": shutil.which("python") or "",
        "config": str(paths.config_file),
        "data": str(paths.data_dir),
        "canvas": f"{width}×{height}",
        "backends": backends.available_backends(config),
        "selected_backend": _safe_backend(config),
        "legacy_catalog": str(paths.legacy_data_dir / "catalog.sqlite3"),
        "legacy_exists": (paths.legacy_data_dir / "catalog.sqlite3").exists(),
    }


def _safe_backend(config: dict[str, Any]) -> str:
    try:
        return backends.choose_backend(config)
    except Exception as exc:
        return f"unavailable ({exc})"


def _choose(connection: sqlite3.Connection, state: dict[str, Any], config: dict[str, Any]) -> sqlite3.Row:
    ratio, maximum = selection_policy(config)
    history = set(str(key) for key in state.get("history", []))
    rows = list(connection.execute(
        """
        SELECT * FROM artworks
        WHERE local_path IS NOT NULL AND broken=0 AND excluded=0
        ORDER BY CASE WHEN last_used IS NULL THEN 0 ELSE 1 END,
                 last_used ASC, is_highlight DESC, RANDOM()
        """
    ))
    rows = [row for row in rows if Path(row["local_path"]).exists() and is_compatible(row, ratio, maximum)]
    available = [row for row in rows if row["key"] not in history]
    if not available:
        state["history"] = []
        available = rows
    if not available:
        raise RuntimeError("No compatible paintings are downloaded; run `opencanvas bootstrap --count 100`")
    return random.SystemRandom().choice(available[: min(40, len(available))])


def _row_usable(row: sqlite3.Row, config: dict[str, Any]) -> bool:
    if not row["local_path"] or not Path(row["local_path"]).exists():
        return False
    ratio, maximum = selection_policy(config)
    return is_compatible(row, ratio, maximum)


def _compatible_rows(
    connection: sqlite3.Connection,
    ratio: float,
    maximum: float,
    *,
    downloaded: bool,
) -> list[sqlite3.Row]:
    query = "SELECT * FROM artworks WHERE broken=0 AND excluded=0"
    if downloaded:
        query += " AND local_path IS NOT NULL"
    return [row for row in connection.execute(query) if is_compatible(row, ratio, maximum)]


def _library_bytes(connection: sqlite3.Connection) -> int:
    return int(connection.execute(
        "SELECT COALESCE(SUM(file_bytes), 0) FROM artworks WHERE broken=0"
    ).fetchone()[0])


def _load_state(paths: AppPaths) -> dict[str, Any]:
    try:
        value = json.loads(paths.state_file.read_text(encoding="utf-8"))
        return value if isinstance(value, dict) else {}
    except (OSError, json.JSONDecodeError):
        return {}


def _save_state(paths: AppPaths, state: dict[str, Any]) -> None:
    paths.data_dir.mkdir(parents=True, exist_ok=True)
    temporary = paths.state_file.with_suffix(".tmp")
    temporary.write_text(json.dumps(state, indent=2) + "\n", encoding="utf-8")
    temporary.replace(paths.state_file)


def _replace_symlink(link: Path, target: Path) -> None:
    temporary = link.with_suffix(".tmp")
    temporary.unlink(missing_ok=True)
    temporary.symlink_to(target)
    temporary.replace(link)


def _notify(row: sqlite3.Row, config: dict[str, Any]) -> None:
    if not config["schedule"].get("notify", True) or not shutil.which("notify-send"):
        return
    subtitle = row["artist"] + (f" · {row['artwork_date']}" if row["artwork_date"] else "")
    subprocess.run(
        ["notify-send", "--app-name=OpenCanvas", "Today's painting", f"{row['title']}\n{subtitle}"],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        check=False,
    )
