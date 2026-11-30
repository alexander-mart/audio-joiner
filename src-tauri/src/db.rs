//! SQLite persistence for topics, notes, joins, and the pre-topic inbox.

mod error;
mod models;
mod schema;

pub use error::{DbError, DbResult};
pub use models::{
    Join, JoinPartSnapshot, NewJoin, NewNote, Note, NoteImportOutcome, Topic,
};

use models::{Join as JoinRow, JoinPartSnapshot as Part, Note as NoteRow, Topic as TopicRow};
use rusqlite::{params, Connection, OptionalExtension, Row};
use schema::{migrate, DB_FILENAME};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub struct Database {
    path: PathBuf,
    conn: Mutex<Connection>,
}

impl Database {
    /// Opens (or creates) the database under `app_data_dir`.
    pub fn open(app_data_dir: &Path) -> DbResult<Self> {
        std::fs::create_dir_all(app_data_dir)?;
        let path = app_data_dir.join(DB_FILENAME);
        let conn = Connection::open(&path)?;
        migrate(&conn)?;
        Ok(Self {
            path,
            conn: Mutex::new(conn),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn create_topic(&self, name: &str, created_at: &str) -> DbResult<Topic> {
        let name = name.trim();
        if name.is_empty() {
            return Err(DbError::EmptyTopicName);
        }
        let id = new_id();
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO topics (id, name, created_at) VALUES (?1, ?2, ?3)",
            params![id, name, created_at],
        )?;
        Ok(Topic {
            id,
            name: name.to_string(),
            created_at: created_at.to_string(),
        })
    }

    pub fn list_topics(&self) -> DbResult<Vec<Topic>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, name, created_at FROM topics ORDER BY name COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([], map_topic)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(DbError::from)
    }

    pub fn get_topic(&self, id: &str) -> DbResult<Topic> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, name, created_at FROM topics WHERE id = ?1",
            [id],
            map_topic,
        )
        .optional()?
        .ok_or_else(|| DbError::TopicNotFound(id.to_string()))
    }

    pub fn find_note_by_content_hash(&self, content_hash: &str) -> DbResult<Option<Note>> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, topic_id, title, recorded_at, duration_ms, original_filename,
                    content_hash, copy_path, sort_order
             FROM notes WHERE content_hash = ?1",
            [content_hash],
            map_note,
        )
        .optional()
        .map_err(DbError::from)
    }

    /// Imports a note. The same `content_hash` never creates a second row (SPEC dedup).
    pub fn import_note(&self, input: NewNote<'_>) -> DbResult<NoteImportOutcome> {
        if let Some(tid) = input.topic_id {
            self.get_topic(tid)?;
        }
        if let Some(existing) = self.find_note_by_content_hash(input.content_hash)? {
            return Ok(NoteImportOutcome::Existing { note: existing });
        }

        let id = new_id();
        let sort_order = self.next_note_sort_order(input.topic_id)?;

        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO notes (
               id, topic_id, title, recorded_at, duration_ms,
               original_filename, content_hash, copy_path, sort_order
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                id,
                input.topic_id,
                input.title,
                input.recorded_at,
                input.duration_ms,
                input.original_filename,
                input.content_hash,
                input.copy_path,
                sort_order,
            ],
        )?;

        Ok(NoteImportOutcome::Created {
            note: Note {
                id,
                topic_id: input.topic_id.map(str::to_string),
                title: input.title.to_string(),
                recorded_at: input.recorded_at.to_string(),
                duration_ms: input.duration_ms,
                original_filename: input.original_filename.to_string(),
                content_hash: input.content_hash.to_string(),
                copy_path: input.copy_path.to_string(),
                sort_order,
            },
        })
    }

    /// Notes waiting for a topic assignment (`topic_id` IS NULL).
    pub fn list_inbox(&self) -> DbResult<Vec<Note>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, topic_id, title, recorded_at, duration_ms, original_filename,
                    content_hash, copy_path, sort_order
             FROM notes
             WHERE topic_id IS NULL
             ORDER BY sort_order, recorded_at",
        )?;
        let rows = stmt.query_map([], map_note)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(DbError::from)
    }

    pub fn list_notes_in_topic(&self, topic_id: &str) -> DbResult<Vec<Note>> {
        let conn = self.conn.lock().unwrap();
        let manual_order: i32 = conn
            .query_row(
                "SELECT manual_order FROM topics WHERE id = ?1",
                [topic_id],
                |row| row.get(0),
            )
            .optional()?
            .unwrap_or(-1);
        if manual_order < 0 {
            return Ok(Vec::new());
        }
        let order_clause = if manual_order == 0 {
            "ORDER BY recorded_at, sort_order, id"
        } else {
            "ORDER BY sort_order, recorded_at, id"
        };
        let sql = format!(
            "SELECT id, topic_id, title, recorded_at, duration_ms, original_filename,
                    content_hash, copy_path, sort_order
             FROM notes
             WHERE topic_id = ?1
             {order_clause}"
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map([topic_id], map_note)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(DbError::from)
    }

    pub fn assign_inbox_note_to_topic(&self, note_id: &str, topic_id: &str) -> DbResult<Note> {
        self.get_topic(topic_id)?;
        let sort_order = self.next_note_sort_order(Some(topic_id))?;
        let changed = {
            let conn = self.conn.lock().unwrap();
            conn.execute(
                "UPDATE notes SET topic_id = ?1, sort_order = ?2
                 WHERE id = ?3 AND topic_id IS NULL",
                params![topic_id, sort_order, note_id],
            )?
        };
        if changed > 0 {
            return self.get_note(note_id);
        }
        let note = self.get_note(note_id)?;
        if note.topic_id.is_some() {
            return Ok(note);
        }
        Err(DbError::NoteNotFound(note_id.to_string()))
    }

    pub fn move_note_to_topic(&self, note_id: &str, topic_id: &str) -> DbResult<Note> {
        self.get_topic(topic_id)?;
        let sort_order = self.next_note_sort_order(Some(topic_id))?;
        let conn = self.conn.lock().unwrap();
        let changed = conn.execute(
            "UPDATE notes SET topic_id = ?1, sort_order = ?2 WHERE id = ?3",
            params![topic_id, sort_order, note_id],
        )?;
        if changed == 0 {
            return Err(DbError::NoteNotFound(note_id.to_string()));
        }
        drop(conn);
        self.get_note(note_id)
    }

    pub fn set_note_order_in_topic(&self, topic_id: &str, ordered_note_ids: &[String]) -> DbResult<()> {
        self.get_topic(topic_id)?;
        let conn = self.conn.lock().unwrap();
        let tx = conn.unchecked_transaction()?;
        for (index, note_id) in ordered_note_ids.iter().enumerate() {
            let updated = tx.execute(
                "UPDATE notes SET sort_order = ?1
                 WHERE id = ?2 AND topic_id = ?3",
                params![index as i32, note_id, topic_id],
            )?;
            if updated == 0 {
                return Err(DbError::NoteNotFound(note_id.clone()));
            }
        }
        tx.execute(
            "UPDATE topics SET manual_order = 1 WHERE id = ?1",
            [topic_id],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn update_note(
        &self,
        note_id: &str,
        title: Option<&str>,
        recorded_at: Option<&str>,
    ) -> DbResult<Note> {
        if title.is_none() && recorded_at.is_none() {
            return self.get_note(note_id);
        }
        let changed = {
            let conn = self.conn.lock().unwrap();
            match (title, recorded_at) {
                (Some(t), Some(r)) => conn.execute(
                    "UPDATE notes SET title = ?1, recorded_at = ?2 WHERE id = ?3",
                    params![t, r, note_id],
                )?,
                (Some(t), None) => {
                    conn.execute("UPDATE notes SET title = ?1 WHERE id = ?2", params![t, note_id])?
                }
                (None, Some(r)) => conn.execute(
                    "UPDATE notes SET recorded_at = ?1 WHERE id = ?2",
                    params![r, note_id],
                )?,
                (None, None) => unreachable!(),
            }
        };
        if changed == 0 {
            return Err(DbError::NoteNotFound(note_id.to_string()));
        }
        self.get_note(note_id)
    }

    pub fn delete_note(&self, note_id: &str) -> DbResult<()> {
        let conn = self.conn.lock().unwrap();
        let changed = conn.execute("DELETE FROM notes WHERE id = ?1", [note_id])?;
        if changed == 0 {
            return Err(DbError::NoteNotFound(note_id.to_string()));
        }
        Ok(())
    }

    pub fn get_note(&self, note_id: &str) -> DbResult<Note> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, topic_id, title, recorded_at, duration_ms, original_filename,
                    content_hash, copy_path, sort_order
             FROM notes WHERE id = ?1",
            [note_id],
            map_note,
        )
        .optional()?
        .ok_or_else(|| DbError::NoteNotFound(note_id.to_string()))
    }

    pub fn create_join(&self, input: NewJoin<'_>) -> DbResult<Join> {
        self.get_topic(input.topic_id)?;
        let id = new_id();
        let sort_order = self.next_join_sort_order(input.topic_id)?;

        let conn = self.conn.lock().unwrap();
        let tx = conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO joins (
               id, built_at, topic_id, sort_order, output_mp3_path, markdown_manifest
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                id,
                input.built_at,
                input.topic_id,
                sort_order,
                input.output_mp3_path,
                input.markdown_manifest,
            ],
        )?;
        for (position, part) in input.parts.iter().enumerate() {
            tx.execute(
                "INSERT INTO join_parts (
                   join_id, position, note_id, title, recorded_at, piece_index
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    id,
                    position as i32,
                    part.note_id,
                    part.title,
                    part.recorded_at,
                    part.piece_index.map(|p| p as i64),
                ],
            )?;
        }
        tx.commit()?;
        drop(conn);

        Ok(Join {
            id,
            built_at: input.built_at.to_string(),
            topic_id: input.topic_id.to_string(),
            sort_order,
            parts: input.parts.to_vec(),
            output_mp3_path: input.output_mp3_path.to_string(),
            markdown_manifest: input.markdown_manifest.to_string(),
        })
    }

    pub fn list_joins(&self) -> DbResult<Vec<Join>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, built_at, topic_id, sort_order, output_mp3_path, markdown_manifest
             FROM joins
             ORDER BY built_at DESC, sort_order",
        )?;
        let join_rows: Vec<JoinRow> = stmt
            .query_map([], |row| {
                Ok(JoinRow {
                    id: row.get(0)?,
                    built_at: row.get(1)?,
                    topic_id: row.get(2)?,
                    sort_order: row.get(3)?,
                    parts: Vec::new(),
                    output_mp3_path: row.get(4)?,
                    markdown_manifest: row.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut joins = Vec::with_capacity(join_rows.len());
        for mut join in join_rows {
            join.parts = load_join_parts(&conn, &join.id)?;
            joins.push(join);
        }
        Ok(joins)
    }

    pub fn list_joins_for_topic(&self, topic_id: &str) -> DbResult<Vec<Join>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, built_at, topic_id, sort_order, output_mp3_path, markdown_manifest
             FROM joins
             WHERE topic_id = ?1
             ORDER BY sort_order, built_at DESC",
        )?;
        let join_rows: Vec<JoinRow> = stmt
            .query_map([topic_id], |row| {
                Ok(JoinRow {
                    id: row.get(0)?,
                    built_at: row.get(1)?,
                    topic_id: row.get(2)?,
                    sort_order: row.get(3)?,
                    parts: Vec::new(),
                    output_mp3_path: row.get(4)?,
                    markdown_manifest: row.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut joins = Vec::with_capacity(join_rows.len());
        for mut join in join_rows {
            join.parts = load_join_parts(&conn, &join.id)?;
            joins.push(join);
        }
        Ok(joins)
    }

    pub fn get_join(&self, join_id: &str) -> DbResult<Join> {
        let conn = self.conn.lock().unwrap();
        let mut join = conn
            .query_row(
                "SELECT id, built_at, topic_id, sort_order, output_mp3_path, markdown_manifest
                 FROM joins WHERE id = ?1",
                [join_id],
                |row| {
                    Ok(JoinRow {
                        id: row.get(0)?,
                        built_at: row.get(1)?,
                        topic_id: row.get(2)?,
                        sort_order: row.get(3)?,
                        parts: Vec::new(),
                        output_mp3_path: row.get(4)?,
                        markdown_manifest: row.get(5)?,
                    })
                },
            )
            .optional()?
            .ok_or_else(|| DbError::JoinNotFound(join_id.to_string()))?;
        join.parts = load_join_parts(&conn, &join.id)?;
        Ok(join)
    }

    pub fn delete_join(&self, join_id: &str) -> DbResult<()> {
        let conn = self.conn.lock().unwrap();
        let changed = conn.execute("DELETE FROM joins WHERE id = ?1", [join_id])?;
        if changed == 0 {
            return Err(DbError::JoinNotFound(join_id.to_string()));
        }
        Ok(())
    }

    fn next_note_sort_order(&self, topic_id: Option<&str>) -> DbResult<i32> {
        let conn = self.conn.lock().unwrap();
        let max: Option<i32> = match topic_id {
            Some(tid) => conn.query_row(
                "SELECT MAX(sort_order) FROM notes WHERE topic_id = ?1",
                [tid],
                |row| row.get(0),
            )?,
            None => conn.query_row(
                "SELECT MAX(sort_order) FROM notes WHERE topic_id IS NULL",
                [],
                |row| row.get(0),
            )?,
        };
        Ok(max.unwrap_or(-1) + 1)
    }

    fn next_join_sort_order(&self, topic_id: &str) -> DbResult<i32> {
        let conn = self.conn.lock().unwrap();
        let max: Option<i32> = conn.query_row(
            "SELECT MAX(sort_order) FROM joins WHERE topic_id = ?1",
            [topic_id],
            |row| row.get(0),
        )?;
        Ok(max.unwrap_or(-1) + 1)
    }
}

impl From<std::io::Error> for DbError {
    fn from(value: std::io::Error) -> Self {
        DbError::Io(value)
    }
}

fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

fn map_topic(row: &Row<'_>) -> rusqlite::Result<TopicRow> {
    Ok(TopicRow {
        id: row.get(0)?,
        name: row.get(1)?,
        created_at: row.get(2)?,
    })
}

fn map_note(row: &Row<'_>) -> rusqlite::Result<NoteRow> {
    Ok(NoteRow {
        id: row.get(0)?,
        topic_id: row.get(1)?,
        title: row.get(2)?,
        recorded_at: row.get(3)?,
        duration_ms: row.get(4)?,
        original_filename: row.get(5)?,
        content_hash: row.get(6)?,
        copy_path: row.get(7)?,
        sort_order: row.get(8)?,
    })
}

fn load_join_parts(conn: &Connection, join_id: &str) -> rusqlite::Result<Vec<Part>> {
    let mut stmt = conn.prepare(
        "SELECT note_id, title, recorded_at, piece_index
         FROM join_parts
         WHERE join_id = ?1
         ORDER BY position",
    )?;
    let rows = stmt.query_map([join_id], |row| {
        let piece_index: Option<i64> = row.get(3)?;
        Ok(Part {
            note_id: row.get(0)?,
            title: row.get(1)?,
            recorded_at: row.get(2)?,
            piece_index: piece_index.map(|p| p as u32),
        })
    })?;
    rows.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::NewNote;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_db_dir() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("audio-joiner-db-test-{nanos}"));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn fresh_db_is_schema_v2_with_manual_order_default() {
        let dir = temp_db_dir();
        let db = Database::open(&dir).unwrap();
        let conn = db.conn.lock().unwrap();
        let version: i32 = conn
            .query_row(
                "SELECT version FROM schema_version LIMIT 1",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(version, 2);
        drop(conn);
        let topic = db.create_topic("t", "2026-01-01T00:00:00+00:00").unwrap();
        let conn = db.conn.lock().unwrap();
        let manual: i32 = conn
            .query_row(
                "SELECT manual_order FROM topics WHERE id = ?1",
                [&topic.id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(manual, 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn list_notes_uses_recorded_at_while_manual_order_zero() {
        let dir = temp_db_dir();
        let db = Database::open(&dir).unwrap();
        let topic = db.create_topic("t", "2026-01-01T00:00:00+00:00").unwrap();
        let n1 = db
            .import_note(NewNote {
                topic_id: Some(&topic.id),
                title: "later",
                recorded_at: "2026-02-02T00:00:00+00:00",
                duration_ms: 1000,
                original_filename: "a.mp3",
                content_hash: "hash-a",
                copy_path: "/tmp/a.mp3",
            })
            .unwrap();
        let n2 = db
            .import_note(NewNote {
                topic_id: Some(&topic.id),
                title: "earlier",
                recorded_at: "2026-01-01T00:00:00+00:00",
                duration_ms: 1000,
                original_filename: "b.mp3",
                content_hash: "hash-b",
                copy_path: "/tmp/b.mp3",
            })
            .unwrap();
        let id_later = match n1 {
            NoteImportOutcome::Created { note } => note.id,
            _ => panic!("expected created"),
        };
        let id_earlier = match n2 {
            NoteImportOutcome::Created { note } => note.id,
            _ => panic!("expected created"),
        };
        db.set_note_order_in_topic(&topic.id, &[id_later.clone(), id_earlier.clone()])
            .unwrap();
        {
            let conn = db.conn.lock().unwrap();
            conn.execute(
                "UPDATE topics SET manual_order = 0 WHERE id = ?1",
                [&topic.id],
            )
            .unwrap();
        }
        let listed = db.list_notes_in_topic(&topic.id).unwrap();
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[0].id, id_earlier);
        assert_eq!(listed[1].id, id_later);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn set_note_order_sets_manual_order_and_list_follows_ids() {
        let dir = temp_db_dir();
        let db = Database::open(&dir).unwrap();
        let topic = db.create_topic("t", "2026-01-01T00:00:00+00:00").unwrap();
        let n1 = db
            .import_note(NewNote {
                topic_id: Some(&topic.id),
                title: "a",
                recorded_at: "2026-02-02T00:00:00+00:00",
                duration_ms: 1000,
                original_filename: "a.mp3",
                content_hash: "hash-c",
                copy_path: "/tmp/c.mp3",
            })
            .unwrap();
        let n2 = db
            .import_note(NewNote {
                topic_id: Some(&topic.id),
                title: "b",
                recorded_at: "2026-01-01T00:00:00+00:00",
                duration_ms: 1000,
                original_filename: "b.mp3",
                content_hash: "hash-d",
                copy_path: "/tmp/d.mp3",
            })
            .unwrap();
        let id_a = match n1 {
            NoteImportOutcome::Created { note } => note.id,
            _ => panic!("expected created"),
        };
        let id_b = match n2 {
            NoteImportOutcome::Created { note } => note.id,
            _ => panic!("expected created"),
        };
        db.set_note_order_in_topic(&topic.id, &[id_b.clone(), id_a.clone()])
            .unwrap();
        let conn = db.conn.lock().unwrap();
        let manual: i32 = conn
            .query_row(
                "SELECT manual_order FROM topics WHERE id = ?1",
                [&topic.id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(manual, 1);
        drop(conn);
        let listed = db.list_notes_in_topic(&topic.id).unwrap();
        assert_eq!(listed[0].id, id_b);
        assert_eq!(listed[1].id, id_a);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn import_note_dedup_by_content_hash() {
        let dir = temp_db_dir();
        let db = Database::open(&dir).unwrap();
        let input = NewNote {
            topic_id: None,
            title: "x",
            recorded_at: "2026-01-01T00:00:00+00:00",
            duration_ms: 500,
            original_filename: "x.mp3",
            content_hash: "same-hash",
            copy_path: "/tmp/x1.mp3",
        };
        let first = db.import_note(input).unwrap();
        let id_first = match first {
            NoteImportOutcome::Created { note } => note.id,
            _ => panic!("expected created"),
        };
        let second = db
            .import_note(NewNote {
                topic_id: None,
                title: "y",
                recorded_at: "2026-01-02T00:00:00+00:00",
                duration_ms: 600,
                original_filename: "y.mp3",
                content_hash: "same-hash",
                copy_path: "/tmp/x2.mp3",
            })
            .unwrap();
        match second {
            NoteImportOutcome::Existing { note } => assert_eq!(note.id, id_first),
            NoteImportOutcome::Created { .. } => panic!("expected existing"),
        }
        let conn = db.conn.lock().unwrap();
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM notes WHERE content_hash = ?1",
                ["same-hash"],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}