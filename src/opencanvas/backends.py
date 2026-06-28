from __future__ import annotations

import os
import shlex
import shutil
import subprocess
import time
from pathlib import Path
from typing import Any


class BackendError(RuntimeError):
    pass


def _run(argv: list[str], timeout: int = 20) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        argv,
        text=True,
        capture_output=True,
        timeout=timeout,
        check=False,
    )


def _running(name: str) -> bool:
    return bool(shutil.which("pgrep") and _run(["pgrep", "-x", name], 5).returncode == 0)


def available_backends(config: dict[str, Any]) -> dict[str, bool]:
    desktop = os.environ.get("XDG_CURRENT_DESKTOP", "").casefold()
    return {
        "awww": bool(shutil.which("awww")),
        "swww": bool(shutil.which("swww")),
        "hyprpaper": bool(shutil.which("hyprctl") and ("hyprland" in desktop or _running("hyprpaper"))),
        "swaybg": bool(shutil.which("swaybg")),
        "waypaper": bool(shutil.which("waypaper")),
        "gnome": bool(shutil.which("gsettings") and "gnome" in desktop),
        "cinnamon": bool(shutil.which("gsettings") and "cinnamon" in desktop),
        "mate": bool(shutil.which("gsettings") and "mate" in desktop),
        "kde": bool(shutil.which("plasma-apply-wallpaperimage") and any(x in desktop for x in ("kde", "plasma"))),
        "xfce": bool(shutil.which("xfconf-query") and "xfce" in desktop),
        "feh": bool(shutil.which("feh") and os.environ.get("DISPLAY")),
        "nitrogen": bool(shutil.which("nitrogen") and os.environ.get("DISPLAY")),
        "xwallpaper": bool(shutil.which("xwallpaper") and os.environ.get("DISPLAY")),
        "custom": bool(str(config["wallpaper"].get("custom_command", "")).strip()),
    }


def choose_backend(config: dict[str, Any]) -> str:
    requested = str(config["wallpaper"].get("backend", "auto"))
    available = available_backends(config)
    if requested != "auto":
        if not available.get(requested, False):
            raise BackendError(f"Requested wallpaper backend is unavailable: {requested}")
        return requested

    desktop = os.environ.get("XDG_CURRENT_DESKTOP", "").casefold()
    preferred: list[str] = []
    if "gnome" in desktop:
        preferred.append("gnome")
    if "cinnamon" in desktop:
        preferred.append("cinnamon")
    if "mate" in desktop:
        preferred.append("mate")
    if any(value in desktop for value in ("kde", "plasma")):
        preferred.append("kde")
    if "xfce" in desktop:
        preferred.append("xfce")
    if "hyprland" in desktop:
        preferred.extend(["awww", "swww", "hyprpaper", "swaybg", "waypaper"])
    else:
        preferred.extend(["awww", "swww", "swaybg", "waypaper"])
    preferred.extend(["feh", "nitrogen", "xwallpaper", "custom"])

    for name in preferred:
        if available.get(name):
            return name
    raise BackendError("No supported wallpaper backend is available")


def apply_wallpaper(path: Path, config: dict[str, Any]) -> str:
    backend = choose_backend(config)
    absolute = str(path.resolve())
    transition = str(float(config["wallpaper"].get("transition_duration", 2.0)))
    monitor = str(config["display"].get("monitor", ""))

    if backend in {"awww", "swww"}:
        result = _run([
            backend, "img", absolute,
            "--resize", "crop",
            "--transition-type", "fade",
            "--transition-duration", transition,
        ])
    elif backend == "hyprpaper":
        # Newer hyprpaper releases expose a single reload operation. Keep the
        # preload/wallpaper sequence as a compatibility fallback.
        result = _run(["hyprctl", "hyprpaper", "reload", f"{monitor},{absolute}"])
        if result.returncode != 0:
            _run(["hyprctl", "hyprpaper", "preload", absolute])
            result = _run(["hyprctl", "hyprpaper", "wallpaper", f"{monitor},{absolute}"])
    elif backend == "swaybg":
        if shutil.which("pkill"):
            _run(["pkill", "-x", "swaybg"], 5)
        subprocess.Popen(
            ["swaybg", "-i", absolute, "-m", "fill"],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            start_new_session=True,
        )
        time.sleep(0.4)
        if not _running("swaybg"):
            raise BackendError("swaybg failed to start")
        return backend
    elif backend == "waypaper":
        result = _run(["waypaper", "--wallpaper", absolute])
    elif backend == "gnome":
        uri = path.resolve().as_uri()
        commands = [
            ["gsettings", "set", "org.gnome.desktop.background", "picture-uri", uri],
            ["gsettings", "set", "org.gnome.desktop.background", "picture-uri-dark", uri],
            ["gsettings", "set", "org.gnome.desktop.background", "picture-options", "zoom"],
        ]
        for command in commands:
            result = _run(command)
            if result.returncode != 0:
                break
    elif backend == "cinnamon":
        result = _run(["gsettings", "set", "org.cinnamon.desktop.background", "picture-uri", path.resolve().as_uri()])
    elif backend == "mate":
        result = _run(["gsettings", "set", "org.mate.background", "picture-filename", absolute])
    elif backend == "kde":
        result = _run(["plasma-apply-wallpaperimage", absolute])
    elif backend == "xfce":
        listed = _run(["xfconf-query", "-c", "xfce4-desktop", "-l"])
        properties = [line for line in listed.stdout.splitlines() if line.endswith("last-image")]
        if not properties:
            raise BackendError("No XFCE desktop wallpaper properties were found")
        result = listed
        for prop in properties:
            result = _run(["xfconf-query", "-c", "xfce4-desktop", "-p", prop, "-s", absolute])
            if result.returncode != 0:
                break
    elif backend == "feh":
        result = _run(["feh", "--bg-fill", absolute])
    elif backend == "nitrogen":
        result = _run(["nitrogen", "--set-zoom-fill", "--save", absolute])
    elif backend == "xwallpaper":
        result = _run(["xwallpaper", "--zoom", absolute])
    elif backend == "custom":
        template = str(config["wallpaper"]["custom_command"])
        result = _run([part.format(path=absolute) for part in shlex.split(template)])
    else:
        raise BackendError(f"Unsupported backend: {backend}")

    if result.returncode != 0:
        raise BackendError(
            f"{backend} failed ({result.returncode}): {result.stderr or result.stdout}"
        )
    return backend
