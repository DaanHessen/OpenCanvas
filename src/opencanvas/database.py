from __future__ import annotations

import shutil
import sqlite3
from pathlib import Path

from .paths import AppPaths

SCHEMA = """
CREATE TABLE IF NOT EXISTS artworks (
    key TEXT PRIMARY KEY,
    source TEXT NOT NULL,
    source_id TEXT NOT NULL,
    title TEXT NOT NULL,
    artist TEXT NOT NULL,
    artwork_date TEXT,
    place TEXT,
    museum TEXT NOT NULL,
    object_url TEXT,
    image_url TEXT NOT NULL,
    local_path TEXT,
    source_width INTEGER,
    source_height INTEGER,
    file_bytes INTEGER,
    is_highlight INTEGER NOT NULL DEFAULT 0,
    downloaded_at TEXT,
    last_used TEXT,
    use_count INTEGER NOT NULL DEFAULT 0,
    broken INTEGER NOT NULL DEFAULT 0,
    excluded INTEGER NOT NULL DEFAULT 0,
    error TEXT
);
CREATE INDEX IF NOT EXISTS idx_artworks_downloaded
    ON artworks(local_path, broken, excluded);
CREATE INDEX IF NOT EXISTS idx_artworks_usage
    ON artworks(last_used, use_count);
"""


def migrate_legacy_database(paths: AppPaths) -> bool:
    legacy = paths.legacy_data_dir / "catalog.sqlite3"
    if paths.database_file.exists() or not legacy.exists():
        return False
    paths.data_dir.mkdir(parents=True, exist_ok=True)
    shutil.copy2(legacy, paths.database_file)
    legacy_state = paths.legacy_data_dir / "state.json"
    if legacy_state.exists() and not paths.state_file.exists():
        shutil.copy2(legacy_state, paths.state_file)
    return True


def connect(paths: AppPaths) -> sqlite3.Connection:
    paths.ensure()
    migrate_legacy_database(paths)
    connection = sqlite3.connect(paths.database_file)
    connection.row_factory = sqlite3.Row
    connection.execute("PRAGMA journal_mode=WAL")
    connection.execute("PRAGMA synchronous=NORMAL")
    connection.executescript(SCHEMA)
    _ensure_column(connection, "artworks", "excluded", "INTEGER NOT NULL DEFAULT 0")
    _ensure_column(connection, "artworks", "error", "TEXT")
    connection.commit()
    return connection


def _ensure_column(
    connection: sqlite3.Connection,
    table: str,
    name: str,
    definition: str,
) -> None:
    columns = {
        row["name"]
        for row in connection.execute(f"PRAGMA table_info({table})")
    }
    if name not in columns:
        connection.execute(f"ALTER TABLE {table} ADD COLUMN {name} {definition}")


def upsert_artwork(connection: sqlite3.Connection, artwork: dict) -> None:
    payload = dict(artwork)
    payload.setdefault("source_width", None)
    payload.setdefault("source_height", None)
    connection.execute(
        """
        INSERT INTO artworks (
            key, source, source_id, title, artist, artwork_date, place,
            museum, object_url, image_url, source_width, source_height,
            is_highlight
        ) VALUES (
            :key, :source, :source_id, :title, :artist, :artwork_date, :place,
            :museum, :object_url, :image_url, :source_width, :source_height,
            :is_highlight
        )
        ON CONFLICT(key) DO UPDATE SET
            title=excluded.title,
            artist=excluded.artist,
            artwork_date=excluded.artwork_date,
            place=excluded.place,
            museum=excluded.museum,
            object_url=excluded.object_url,
            image_url=excluded.image_url,
            source_width=COALESCE(excluded.source_width, artworks.source_width),
            source_height=COALESCE(excluded.source_height, artworks.source_height),
            is_highlight=excluded.is_highlight
        """,
        payload,
    )
