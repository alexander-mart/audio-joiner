use rusqlite::Connection;

pub const DB_FILENAME: &str = "audio-joiner.sqlite";
const SCHEMA_VERSION: i32 = 2;

pub fn migrate(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "PRAGMA foreign_keys = ON;
         CREATE TABLE IF NOT EXISTS schema_version (
           version INTEGER NOT NULL
         );",
    )?;

    let version: i32 = conn
        .query_row(
            "SELECT version FROM schema_version LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    if version < 1 {
        apply_v1(conn)?;
    }
    if version < 2 {
        apply_v2(conn)?;
    }
    if version < SCHEMA_VERSION {
        conn.execute("DELETE FROM schema_version", [])?;
        conn.execute(
            "INSERT INTO schema_version (version) VALUES (?1)",
            [SCHEMA_VERSION],
        )?;
    }

    Ok(())
}

fn apply_v2(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "ALTER TABLE topics ADD COLUMN manual_order INTEGER NOT NULL DEFAULT 0;",
    )
}

fn apply_v1(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS topics (
          id TEXT PRIMARY KEY NOT NULL,
          name TEXT NOT NULL,
          created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS notes (
          id TEXT PRIMARY KEY NOT NULL,
          topic_id TEXT REFERENCES topics(id) ON DELETE SET NULL,
          title TEXT NOT NULL,
          recorded_at TEXT NOT NULL,
          duration_ms INTEGER NOT NULL,
          original_filename TEXT NOT NULL,
          content_hash TEXT NOT NULL,
          copy_path TEXT NOT NULL,
          sort_order INTEGER NOT NULL DEFAULT 0
        );

        CREATE UNIQUE INDEX IF NOT EXISTS idx_notes_content_hash ON notes(content_hash);
        CREATE INDEX IF NOT EXISTS idx_notes_topic_sort ON notes(topic_id, sort_order, recorded_at);

        CREATE TABLE IF NOT EXISTS joins (
          id TEXT PRIMARY KEY NOT NULL,
          built_at TEXT NOT NULL,
          topic_id TEXT NOT NULL REFERENCES topics(id) ON DELETE CASCADE,
          sort_order INTEGER NOT NULL DEFAULT 0,
          output_mp3_path TEXT NOT NULL,
          markdown_manifest TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_joins_topic ON joins(topic_id, sort_order DESC, built_at DESC);

        CREATE TABLE IF NOT EXISTS join_parts (
          join_id TEXT NOT NULL REFERENCES joins(id) ON DELETE CASCADE,
          position INTEGER NOT NULL,
          note_id TEXT NOT NULL,
          title TEXT NOT NULL,
          recorded_at TEXT NOT NULL,
          piece_index INTEGER,
          PRIMARY KEY (join_id, position)
        );
        ",
    )
}