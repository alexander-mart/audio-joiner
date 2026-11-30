use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Topic {
    pub id: String,
    pub name: String,
    /// ISO-8601 with offset, e.g. `2026-11-29T21:34:00+01:00`
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    /// `None` while the file sits in the inbox before a topic is chosen.
    pub topic_id: Option<String>,
    pub title: String,
    /// ISO-8601 with offset or date-only when time is unknown.
    pub recorded_at: String,
    pub duration_ms: i64,
    pub original_filename: String,
    pub content_hash: String,
    pub copy_path: String,
    pub sort_order: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoinPartSnapshot {
    pub note_id: String,
    pub title: String,
    pub recorded_at: String,
    /// Present when a long note was split (e.g. piece 2 of 3).
    pub piece_index: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Join {
    pub id: String,
    pub built_at: String,
    pub topic_id: String,
    pub sort_order: i32,
    pub parts: Vec<JoinPartSnapshot>,
    pub output_mp3_path: String,
    pub markdown_manifest: String,
}

/// Result of importing audio: either a newly stored note or an existing one (same content hash).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum NoteImportOutcome {
    Created { note: Note },
    Existing { note: Note },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewNote<'a> {
    pub topic_id: Option<&'a str>,
    pub title: &'a str,
    pub recorded_at: &'a str,
    pub duration_ms: i64,
    pub original_filename: &'a str,
    pub content_hash: &'a str,
    pub copy_path: &'a str,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewJoin<'a> {
    pub built_at: &'a str,
    pub topic_id: &'a str,
    pub parts: &'a [JoinPartSnapshot],
    pub output_mp3_path: &'a str,
    pub markdown_manifest: &'a str,
}