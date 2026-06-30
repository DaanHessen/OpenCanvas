use anyhow::Result;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Artwork {
    pub key: String,
    pub source: String,
    pub source_id: String,
    pub title: String,
    pub artist: String,
    pub artwork_date: Option<String>,
    pub place: Option<String>,
    pub museum: String,
    pub object_url: Option<String>,
    pub image_url: String,
    pub local_path: Option<String>,
    pub source_width: Option<u32>,
    pub source_height: Option<u32>,
    pub file_bytes: Option<u32>,
    pub is_highlight: bool,
    pub downloaded_at: Option<String>,
    pub last_used: Option<String>,
    pub use_count: u32,
    pub broken: bool,
    pub excluded: bool,
    pub error: Option<String>,
}

const SCHEMA: &str = "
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
";

pub fn connect<P: AsRef<Path>>(path: P) -> Result<Connection> {
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "PRAGMA journal_mode=WAL;
         PRAGMA synchronous=NORMAL;",
    )?;
    conn.execute_batch(SCHEMA)?;
    ensure_columns(&conn)?;
    Ok(conn)
}

fn ensure_columns(conn: &Connection) -> Result<()> {
    let mut stmt = conn.prepare("PRAGMA table_info(artworks)")?;
    let mut rows = stmt.query([])?;
    let mut has_excluded = false;
    let mut has_error = false;

    while let Some(row) = rows.next()? {
        let name: String = row.get(1)?;
        if name == "excluded" {
            has_excluded = true;
        } else if name == "error" {
            has_error = true;
        }
    }

    if !has_excluded {
        conn.execute(
            "ALTER TABLE artworks ADD COLUMN excluded INTEGER NOT NULL DEFAULT 0",
            [],
        )?;
    }
    if !has_error {
        conn.execute("ALTER TABLE artworks ADD COLUMN error TEXT", [])?;
    }

    Ok(())
}

pub fn upsert_artwork(conn: &Connection, art: &Artwork) -> Result<()> {
    conn.execute(
        "INSERT INTO artworks (
            key, source, source_id, title, artist, artwork_date, place,
            museum, object_url, image_url, source_width, source_height,
            is_highlight
        ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7,
            ?8, ?9, ?10, ?11, ?12,
            ?13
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
            is_highlight=excluded.is_highlight",
        params![
            art.key,
            art.source,
            art.source_id,
            art.title,
            art.artist,
            art.artwork_date,
            art.place,
            art.museum,
            art.object_url,
            art.image_url,
            art.source_width,
            art.source_height,
            art.is_highlight,
        ],
    )?;
    Ok(())
}

pub fn get_artwork(conn: &Connection, key: &str) -> Result<Option<Artwork>> {
    let mut stmt = conn.prepare("SELECT * FROM artworks WHERE key = ?1")?;
    let art = stmt
        .query_row(params![key], |row| {
            Ok(Artwork {
                key: row.get("key")?,
                source: row.get("source")?,
                source_id: row.get("source_id")?,
                title: row.get("title")?,
                artist: row.get("artist")?,
                artwork_date: row.get("artwork_date")?,
                place: row.get("place")?,
                museum: row.get("museum")?,
                object_url: row.get("object_url")?,
                image_url: row.get("image_url")?,
                local_path: row.get("local_path")?,
                source_width: row.get("source_width")?,
                source_height: row.get("source_height")?,
                file_bytes: row.get("file_bytes")?,
                is_highlight: row.get("is_highlight")?,
                downloaded_at: row.get("downloaded_at")?,
                last_used: row.get("last_used")?,
                use_count: row.get("use_count")?,
                broken: row.get("broken")?,
                excluded: row.get("excluded")?,
                error: row.get("error")?,
            })
        })
        .optional()?;
    Ok(art)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_db_init_and_upsert() {
        let conn = connect(":memory:").unwrap();
        let art = Artwork {
            key: "test_source_123".into(),
            source: "test".into(),
            source_id: "123".into(),
            title: "Test Title".into(),
            artist: "Test Artist".into(),
            artwork_date: None,
            place: None,
            museum: "Test Museum".into(),
            object_url: None,
            image_url: "http://example.com/img.jpg".into(),
            local_path: None,
            source_width: Some(100),
            source_height: Some(200),
            file_bytes: None,
            is_highlight: false,
            downloaded_at: None,
            last_used: None,
            use_count: 0,
            broken: false,
            excluded: false,
            error: None,
        };
        upsert_artwork(&conn, &art).unwrap();

        let loaded = get_artwork(&conn, "test_source_123").unwrap().unwrap();
        assert_eq!(loaded.title, "Test Title");
        assert_eq!(loaded.source_width, Some(100));
    }
}
