//! Tauri invoke commands. Wired by the integrate agent.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use chrono::{DateTime, Local, NaiveDate, SecondsFormat};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::audio::{
    default_manifest_path, format_join_manifest, AudioPipeline, JoinSegment, ManifestLine,
};
use crate::db::{Database, DbError, NewNote, NoteImportOutcome};
use crate::db::{JoinPartSnapshot, NewJoin, Topic};
use crate::plan::{
    chunk_limit_from_minutes, part_display_title, ChunkPlanner, PlanningNote, ProposedChunk,
    DEFAULT_CHUNK_LIMIT_MINUTES, SILENCE_BETWEEN_NOTES_SECS,
};

const SETTINGS_FILE: &str = "settings.json";
const EPS: f64 = 1e-6;

pub struct AppState {
    pub db: Database,
    pub app_data: PathBuf,
    pub chunk_limit: Mutex<u32>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SettingsFile {
    chunk_limit_minutes: u32,
}

pub fn load_chunk_limit_minutes(app_data: &Path) -> Result<u32, String> {
    let path = app_data.join(SETTINGS_FILE);
    if !path.is_file() {
        return Ok(DEFAULT_CHUNK_LIMIT_MINUTES);
    }
    let raw = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let parsed: SettingsFile = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    Ok(parsed.chunk_limit_minutes.max(1))
}

fn save_chunk_limit_minutes(app_data: &Path, minutes: u32) -> Result<(), String> {
    let path = app_data.join(SETTINGS_FILE);
    let body = SettingsFile {
        chunk_limit_minutes: minutes,
    };
    fs::write(path, serde_json::to_string_pretty(&body).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())
}

fn now_iso_local() -> String {
    Local::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

fn map_db_err(err: DbError) -> String {
    err.to_string()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicDto {
    id: String,
    name: String,
    created_at: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteDto {
    id: String,
    topic_id: String,
    title: String,
    recorded_at: String,
    duration_sec: f64,
    original_filename: String,
    content_hash: String,
    copy_path: String,
    sort_order: i32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotePatchDto {
    pub id: String,
    pub title: String,
    pub recorded_at: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InboxItemDto {
    id: String,
    original_filename: String,
    copy_path: String,
    content_hash: String,
    title: String,
    recorded_at: String,
    duration_sec: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JoinPartDto {
    note_id: String,
    title: String,
    recorded_at: String,
    duration_sec: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    piece_index: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    piece_total: Option<u32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JoinDto {
    id: String,
    topic_id: String,
    topic_name: String,
    built_at: String,
    sort_order: i32,
    parts: Vec<JoinPartDto>,
    output_mp3_path: String,
    manifest_markdown: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettingsDto {
    chunk_limit_minutes: u32,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ChunkSegmentDto {
    pub note_id: String,
    pub title: String,
    pub recorded_at: String,
    pub duration_sec: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub piece_index: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub piece_total: Option<u32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProposedChunkDto {
    id: String,
    segments: Vec<ChunkSegmentDto>,
}

fn topic_dto(t: Topic) -> TopicDto {
    TopicDto {
        id: t.id,
        name: t.name,
        created_at: t.created_at,
    }
}

fn note_dto(n: crate::db::Note) -> Result<NoteDto, String> {
    let topic_id = n
        .topic_id
        .ok_or_else(|| format!("note {} is not assigned to a topic", n.id))?;
    Ok(NoteDto {
        id: n.id,
        topic_id,
        title: n.title,
        recorded_at: n.recorded_at,
        duration_sec: n.duration_ms as f64 / 1000.0,
        original_filename: n.original_filename,
        content_hash: n.content_hash,
        copy_path: n.copy_path,
        sort_order: n.sort_order,
    })
}

fn inbox_dto(n: crate::db::Note) -> InboxItemDto {
    InboxItemDto {
        id: n.id,
        original_filename: n.original_filename,
        copy_path: n.copy_path,
        content_hash: n.content_hash,
        title: n.title,
        recorded_at: n.recorded_at,
        duration_sec: n.duration_ms as f64 / 1000.0,
    }
}

fn join_dto(join: crate::db::Join, topic_name: &str, note_durations: &HashMap<String, f64>) -> JoinDto {
    let parts = join
        .parts
        .iter()
        .map(|p| {
            let duration_sec = note_durations.get(&p.note_id).copied().unwrap_or(0.0);
            JoinPartDto {
                note_id: p.note_id.clone(),
                title: p.title.clone(),
                recorded_at: p.recorded_at.clone(),
                duration_sec,
                piece_index: p.piece_index,
                piece_total: None,
            }
        })
        .collect();
    JoinDto {
        id: join.id,
        topic_id: join.topic_id,
        topic_name: topic_name.to_string(),
        built_at: join.built_at,
        sort_order: join.sort_order,
        parts,
        output_mp3_path: join.output_mp3_path,
        manifest_markdown: join.markdown_manifest,
    }
}

fn proposed_to_dto(chunks: Vec<ProposedChunk>, notes: &[crate::db::Note]) -> Vec<ProposedChunkDto> {
    let by_id: HashMap<String, &crate::db::Note> = notes.iter().map(|n| (n.id.clone(), n)).collect();
    chunks
        .into_iter()
        .map(|chunk| {
            let segments: Vec<ChunkSegmentDto> = chunk
                .parts
                .iter()
                .map(|part| {
                    let recorded_at = by_id
                        .get(&part.note_id)
                        .map(|n| n.recorded_at.as_str())
                        .unwrap_or("")
                        .to_string();
                    ChunkSegmentDto {
                        note_id: part.note_id.clone(),
                        title: part.title.clone(),
                        recorded_at,
                        duration_sec: part.duration_secs,
                        piece_index: part.piece.as_ref().map(|p| p.index),
                        piece_total: part.piece.as_ref().map(|p| p.total),
                    }
                })
                .collect();
            ProposedChunkDto {
                id: uuid::Uuid::new_v4().to_string(),
                segments,
            }
        })
        .collect()
}

fn chunk_segments_from_plan(
    chunks: &[ProposedChunk],
    chunk_index: usize,
    notes: &[crate::db::Note],
) -> Result<Vec<ChunkSegmentDto>, String> {
    let chunk = chunks
        .get(chunk_index)
        .ok_or_else(|| "chunk not found".to_string())?;
    let by_id: HashMap<String, &crate::db::Note> = notes.iter().map(|n| (n.id.clone(), n)).collect();
    Ok(chunk
        .parts
        .iter()
        .map(|part| {
            let recorded_at = by_id
                .get(&part.note_id)
                .map(|n| n.recorded_at.as_str())
                .unwrap_or("")
                .to_string();
            ChunkSegmentDto {
                note_id: part.note_id.clone(),
                title: part.title.clone(),
                recorded_at,
                duration_sec: part.duration_secs,
                piece_index: part.piece.as_ref().map(|p| p.index),
                piece_total: part.piece.as_ref().map(|p| p.total),
            }
        })
        .collect())
}

fn segments_total_secs(segments: &[ChunkSegmentDto]) -> f64 {
    if segments.is_empty() {
        return 0.0;
    }
    let body: f64 = segments.iter().map(|s| s.duration_sec).sum();
    let gaps = (segments.len().saturating_sub(1)) as f64 * SILENCE_BETWEEN_NOTES_SECS;
    body + gaps
}

fn slice_start_ms(seg: &ChunkSegmentDto, limit_minutes: u32) -> Option<u64> {
    seg.piece_index.map(|idx| {
        let limit_ms = chunk_limit_from_minutes(limit_minutes) * 1000.0;
        ((idx.saturating_sub(1)) as f64 * limit_ms) as u64
    })
}

#[tauri::command]
pub fn ping() -> &'static str {
    "ok"
}

#[tauri::command]
pub fn list_topics(state: State<'_, AppState>) -> Result<Vec<TopicDto>, String> {
    state
        .db
        .list_topics()
        .map(|rows| rows.into_iter().map(topic_dto).collect())
        .map_err(map_db_err)
}

#[tauri::command]
pub fn create_topic(state: State<'_, AppState>, name: String) -> Result<TopicDto, String> {
    let created_at = now_iso_local();
    state
        .db
        .create_topic(name.trim(), &created_at)
        .map(topic_dto)
        .map_err(map_db_err)
}

#[tauri::command]
pub fn list_notes(state: State<'_, AppState>, topic_id: String) -> Result<Vec<NoteDto>, String> {
    state
        .db
        .list_notes_in_topic(&topic_id)
        .map_err(map_db_err)?
        .into_iter()
        .map(note_dto)
        .collect()
}

#[tauri::command]
pub fn list_inbox(state: State<'_, AppState>) -> Result<Vec<InboxItemDto>, String> {
    Ok(state
        .db
        .list_inbox()
        .map_err(map_db_err)?
        .into_iter()
        .map(inbox_dto)
        .collect())
}

fn allowed_import_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|ext| {
            let lower = ext.to_ascii_lowercase();
            matches!(lower.as_str(), "mp3" | "m4a" | "aac")
        })
        .unwrap_or(false)
}

fn validate_import_paths(paths: &[String]) -> Result<(), String> {
    for path_str in paths {
        let path = Path::new(path_str);
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(path_str.as_str());
        if !allowed_import_extension(path) {
            return Err(format!(
                "Only MP3 and M4A/AAC files can be imported: {name}"
            ));
        }
    }
    Ok(())
}

#[tauri::command]
pub fn import_files(
    state: State<'_, AppState>,
    paths: Vec<String>,
    durations_ms: Option<Vec<i64>>,
) -> Result<Vec<InboxItemDto>, String> {
    let durations = match durations_ms {
        Some(values) if values.len() == paths.len() => Some(values.into_iter().map(Some).collect()),
        Some(_) => return Err("duration count does not match files".into()),
        None => None,
    };
    import_files_inner(&state, paths, durations)
}

fn import_files_inner(
    state: &AppState,
    paths: Vec<String>,
    durations_ms: Option<Vec<Option<i64>>>,
) -> Result<Vec<InboxItemDto>, String> {
    validate_import_paths(&paths)?;
    if let Some(durations) = &durations_ms {
        if durations.len() != paths.len() {
            return Err("duration count does not match files".into());
        }
    }

    let inbox = state.app_data.join("inbox");
    fs::create_dir_all(&inbox).map_err(|e| e.to_string())?;

    let mut out = Vec::with_capacity(paths.len());
    for (index, path_str) in paths.iter().enumerate() {
        let source = PathBuf::from(path_str);
        let original_filename = source
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| format!("invalid path: {path_str}"))?
            .to_string();

        let dest_name = format!("{}-{}", uuid::Uuid::new_v4(), original_filename);
        let dest = inbox.join(&dest_name);
        fs::copy(&source, &dest).map_err(|e| e.to_string())?;

        let duration_override = durations_ms
            .as_ref()
            .and_then(|all| all.get(index).copied())
            .flatten();
        let import_result = (|| -> Result<InboxItemDto, String> {
            let (meta, duration_ms, content_hash) =
                AudioPipeline::inspect_import(&dest, duration_override).map_err(|e| e.to_string())?;
            let copy_path = dest.to_string_lossy().into_owned();
            let outcome = state
                .db
                .import_note(NewNote {
                    topic_id: None,
                    title: &meta.title,
                    recorded_at: &meta.recorded_at,
                    duration_ms,
                    original_filename: &original_filename,
                    content_hash: &content_hash,
                    copy_path: &copy_path,
                })
                .map_err(map_db_err)?;

            let note = match outcome {
                NoteImportOutcome::Created { note } => note,
                NoteImportOutcome::Existing { note } => {
                    let _ = fs::remove_file(&dest);
                    note
                }
            };
            Ok(inbox_dto(note))
        })();

        if let Err(e) = import_result {
            let _ = fs::remove_file(&dest);
            return Err(e);
        }
        out.push(import_result.unwrap());
    }
    Ok(out)
}

const SHARED_IMPORT_QUEUE: &str = "pending-share.json";

#[derive(Deserialize)]
#[serde(untagged)]
enum SharedQueueItem {
    Path(String),
    Meta {
        path: String,
        #[serde(rename = "durationMs")]
        duration_ms: Option<i64>,
    },
}

/// Imports files the Android share activity copied and listed in `pending-share.json`.
#[tauri::command]
pub fn consume_shared_imports(state: State<'_, AppState>) -> Result<Vec<InboxItemDto>, String> {
    consume_shared_imports_from(&state)
}

pub fn consume_shared_imports_from(state: &AppState) -> Result<Vec<InboxItemDto>, String> {
    let queue = state.app_data.join(SHARED_IMPORT_QUEUE);
    if !queue.is_file() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(&queue).map_err(|e| e.to_string())?;
    let items: Vec<SharedQueueItem> = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    if items.is_empty() {
        let _ = fs::remove_file(&queue);
        return Ok(Vec::new());
    }

    let mut paths = Vec::with_capacity(items.len());
    let mut durations = Vec::with_capacity(items.len());
    for item in items {
        match item {
            SharedQueueItem::Path(path) => {
                paths.push(path);
                durations.push(None);
            }
            SharedQueueItem::Meta { path, duration_ms } => {
                paths.push(path);
                durations.push(duration_ms);
            }
        }
    }

    if let Err(err) = validate_import_paths(&paths) {
        let _ = fs::remove_file(&queue);
        return Err(err);
    }

    let imported = import_files_inner(state, paths.clone(), Some(durations))?;
    for path in &paths {
        let _ = fs::remove_file(path);
    }
    fs::remove_file(&queue).map_err(|e| e.to_string())?;
    Ok(imported)
}

fn normalize_update_title(title: Option<String>) -> Option<String> {
    title.and_then(|t| {
        let trimmed = t.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    })
}

fn normalize_update_recorded_at(value: Option<String>) -> Result<Option<String>, String> {
    let Some(raw) = value else {
        return Ok(None);
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if NaiveDate::parse_from_str(trimmed, "%Y-%m-%d").is_ok() {
        return Ok(Some(trimmed.to_string()));
    }
    if DateTime::parse_from_rfc3339(trimmed).is_ok() {
        return Ok(Some(trimmed.to_string()));
    }
    Err(format!(
        "Recorded date must be YYYY-MM-DD or ISO-8601 with a timezone: {trimmed}"
    ))
}

#[tauri::command]
pub fn update_note(
    state: State<'_, AppState>,
    note_id: String,
    title: Option<String>,
    recorded_at: Option<String>,
) -> Result<NotePatchDto, String> {
    let title = normalize_update_title(title);
    let recorded_at = normalize_update_recorded_at(recorded_at)?;

    if title.is_none() && recorded_at.is_none() {
        let note = state.db.get_note(&note_id).map_err(map_db_err)?;
        return Ok(NotePatchDto {
            id: note.id,
            title: note.title,
            recorded_at: note.recorded_at,
        });
    }

    let note = state
        .db
        .update_note(
            &note_id,
            title.as_deref(),
            recorded_at.as_deref(),
        )
        .map_err(map_db_err)?;
    Ok(NotePatchDto {
        id: note.id,
        title: note.title,
        recorded_at: note.recorded_at,
    })
}

#[tauri::command]
pub fn assign_inbox_to_topic(
    state: State<'_, AppState>,
    inbox_ids: Vec<String>,
    topic_id: String,
) -> Result<(), String> {
    for id in inbox_ids {
        state
            .db
            .assign_inbox_note_to_topic(&id, &topic_id)
            .map_err(map_db_err)?;
    }
    Ok(())
}

#[tauri::command]
pub fn create_topic_and_assign(
    state: State<'_, AppState>,
    inbox_ids: Vec<String>,
    name: String,
) -> Result<TopicDto, String> {
    let created_at = now_iso_local();
    let topic = state
        .db
        .create_topic(name.trim(), &created_at)
        .map_err(map_db_err)?;
    for id in inbox_ids {
        state
            .db
            .assign_inbox_note_to_topic(&id, &topic.id)
            .map_err(map_db_err)?;
    }
    Ok(topic_dto(topic))
}

#[tauri::command]
pub fn reorder_notes(
    state: State<'_, AppState>,
    topic_id: String,
    ordered_note_ids: Vec<String>,
) -> Result<(), String> {
    state
        .db
        .set_note_order_in_topic(&topic_id, &ordered_note_ids)
        .map_err(map_db_err)
}

#[tauri::command]
pub fn move_note_to_topic(
    state: State<'_, AppState>,
    note_id: String,
    target_topic_id: String,
) -> Result<(), String> {
    state
        .db
        .move_note_to_topic(&note_id, &target_topic_id)
        .map(|_| ())
        .map_err(map_db_err)
}

#[tauri::command]
pub fn delete_note(state: State<'_, AppState>, note_id: String) -> Result<(), String> {
    state.db.delete_note(&note_id).map_err(map_db_err)
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<AppSettingsDto, String> {
    let minutes = *state.chunk_limit.lock().unwrap();
    Ok(AppSettingsDto {
        chunk_limit_minutes: minutes,
    })
}

#[tauri::command]
pub fn set_chunk_limit_minutes(state: State<'_, AppState>, minutes: u32) -> Result<(), String> {
    let minutes = minutes.max(1);
    save_chunk_limit_minutes(&state.app_data, minutes)?;
    *state.chunk_limit.lock().unwrap() = minutes;
    Ok(())
}

#[tauri::command]
pub fn propose_chunks(
    state: State<'_, AppState>,
    topic_id: String,
) -> Result<Vec<ProposedChunkDto>, String> {
    let limit = *state.chunk_limit.lock().unwrap();
    let notes = state.db.list_notes_in_topic(&topic_id).map_err(map_db_err)?;
    let planning: Vec<PlanningNote> = notes
        .iter()
        .map(|n| PlanningNote {
            id: n.id.clone(),
            title: n.title.clone(),
            duration_secs: n.duration_ms as f64 / 1000.0,
        })
        .collect();
    let planner = ChunkPlanner::new(chunk_limit_from_minutes(limit));
    let chunks = planner.plan(&planning);
    Ok(proposed_to_dto(chunks, &notes))
}

#[tauri::command]
pub fn list_joins(state: State<'_, AppState>) -> Result<Vec<JoinDto>, String> {
    let joins = state.db.list_joins().map_err(map_db_err)?;
    let topics: HashMap<String, String> = state
        .db
        .list_topics()
        .map_err(map_db_err)?
        .into_iter()
        .map(|t| (t.id, t.name))
        .collect();
    let mut note_cache: HashMap<String, f64> = HashMap::new();
    let mut out = Vec::with_capacity(joins.len());
    for join in joins {
        for part in &join.parts {
            if !note_cache.contains_key(&part.note_id) {
                if let Ok(note) = state.db.get_note(&part.note_id) {
                    note_cache.insert(part.note_id.clone(), note.duration_ms as f64 / 1000.0);
                }
            }
        }
        let name = topics.get(&join.topic_id).map(String::as_str).unwrap_or("Unknown");
        out.push(join_dto(join, name, &note_cache));
    }
    Ok(out)
}

#[tauri::command]
pub fn delete_join(state: State<'_, AppState>, join_id: String) -> Result<(), String> {
    state.db.delete_join(&join_id).map_err(map_db_err)
}

#[tauri::command]
pub fn build_join(
    state: State<'_, AppState>,
    topic_id: String,
    chunk_index: usize,
    segments: Option<Vec<ChunkSegmentDto>>,
) -> Result<JoinDto, String> {
    let limit_minutes = *state.chunk_limit.lock().unwrap();
    let limit_secs = chunk_limit_from_minutes(limit_minutes);
    let notes = state.db.list_notes_in_topic(&topic_id).map_err(map_db_err)?;
    let planning: Vec<PlanningNote> = notes
        .iter()
        .map(|n| PlanningNote {
            id: n.id.clone(),
            title: n.title.clone(),
            duration_secs: n.duration_ms as f64 / 1000.0,
        })
        .collect();
    let planned = ChunkPlanner::new(limit_secs).plan(&planning);

    let segs = match segments {
        Some(custom) if !custom.is_empty() => custom,
        _ => chunk_segments_from_plan(&planned, chunk_index, &notes)?,
    };

    if segs.is_empty() {
        return Err("chunk has no segments".into());
    }
    if segments_total_secs(&segs) > limit_secs + EPS {
        return Err("chunk is longer than the limit; rearrange notes first".into());
    }

    let built_at = now_iso_local();
    let joins_dir = state.app_data.join("joins");
    fs::create_dir_all(&joins_dir).map_err(|e| e.to_string())?;
    let file_stem = built_at.replace(':', "-").replace(['+', ' '], "_");
    let output_mp3 = joins_dir.join(format!("{file_stem}.mp3"));
    let output_manifest = default_manifest_path(&output_mp3).map_err(|e| e.to_string())?;

    let mut audio_segments = Vec::with_capacity(segs.len());
    let mut manifest_lines = Vec::with_capacity(segs.len());
    let mut join_parts = Vec::with_capacity(segs.len());

    for seg in &segs {
        let note = state.db.get_note(&seg.note_id).map_err(map_db_err)?;
        let path = PathBuf::from(&note.copy_path);
        if !path.is_file() {
            return Err(format!("audio copy missing: {}", path.display()));
        }
        let slice_start = slice_start_ms(seg, limit_minutes);
        let slice_duration = if seg.piece_index.is_some() {
            Some((seg.duration_sec * 1000.0).round() as u64)
        } else {
            None
        };
        audio_segments.push(JoinSegment {
            path,
            slice_start_ms: slice_start,
            slice_duration_ms: slice_duration,
        });

        let piece = match (seg.piece_index, seg.piece_total) {
            (Some(i), Some(t)) => Some(crate::plan::SplitPiece { index: i, total: t }),
            _ => None,
        };
        let manifest_title = part_display_title(&seg.title, piece.as_ref());
        manifest_lines.push(ManifestLine {
            recorded_at: seg.recorded_at.clone(),
            title: manifest_title,
        });
        join_parts.push(JoinPartSnapshot {
            note_id: seg.note_id.clone(),
            title: seg.title.clone(),
            recorded_at: seg.recorded_at.clone(),
            piece_index: seg.piece_index,
        });
    }

    AudioPipeline::build_join(
        &built_at,
        &audio_segments,
        &manifest_lines,
        &output_mp3,
        &output_manifest,
    )
    .map_err(|e| e.to_string())?;

    let manifest_md = format_join_manifest(&built_at, &manifest_lines);
    let join = state
        .db
        .create_join(NewJoin {
            built_at: &built_at,
            topic_id: &topic_id,
            parts: &join_parts,
            output_mp3_path: &output_mp3.to_string_lossy(),
            markdown_manifest: &manifest_md,
        })
        .map_err(map_db_err)?;

    let topic = state.db.get_topic(&topic_id).map_err(map_db_err)?;
    let mut durations = HashMap::new();
    for seg in &segs {
        durations.insert(seg.note_id.clone(), seg.duration_sec);
    }
    Ok(join_dto(join, &topic.name, &durations))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowed_import_extension_cases() {
        assert!(allowed_import_extension(Path::new("/x/file.MP3")));
        assert!(allowed_import_extension(Path::new("a.m4a")));
        assert!(allowed_import_extension(Path::new("b.AAC")));
        assert!(!allowed_import_extension(Path::new("c.wav")));
        assert!(!allowed_import_extension(Path::new("noext")));
    }

    #[test]
    fn normalize_update_title_cases() {
        assert_eq!(normalize_update_title(Some("  ".into())), None);
        assert_eq!(
            normalize_update_title(Some("  hello  ".into())),
            Some("hello".to_string())
        );
        assert_eq!(normalize_update_title(None), None);
    }

    #[test]
    fn normalize_update_recorded_at_cases() {
        assert!(normalize_update_recorded_at(Some("2026-11-29".into())).is_ok());
        assert!(normalize_update_recorded_at(Some("2026-11-29T21:34:00+01:00".into())).is_ok());
        assert!(normalize_update_recorded_at(Some("2026-11-29T21:34:00Z".into())).is_ok());
        let bare = normalize_update_recorded_at(Some("2026-11-29T21:34:00".into()));
        assert!(bare.is_err());
        let bad = normalize_update_recorded_at(Some("yesterday".into()));
        assert!(bad.is_err());
    }

    fn temp_app_dir() -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("audio-joiner-share-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn test_state(dir: &Path) -> AppState {
        AppState {
            db: Database::open(dir).unwrap(),
            app_data: dir.to_path_buf(),
            chunk_limit: Mutex::new(DEFAULT_CHUNK_LIMIT_MINUTES),
        }
    }

    #[test]
    fn consume_shared_imports_mp3_creates_inbox_and_removes_queue() {
        let dir = temp_app_dir();
        let source = dir.join("20261205_120000.mp3");
        fs::write(&source, b"not a real mp3").unwrap();
        let queue = dir.join(SHARED_IMPORT_QUEUE);
        fs::write(
            &queue,
            serde_json::json!([{ "path": source, "durationMs": 1500 }]).to_string(),
        )
        .unwrap();

        let state = test_state(&dir);
        let imported = consume_shared_imports_from(&state).unwrap();
        assert_eq!(imported.len(), 1);
        assert!(!queue.exists());
        assert!(!source.exists());
        assert_eq!(state.db.list_inbox().unwrap().len(), 1);
    }

    #[test]
    fn consume_shared_imports_rejects_other_extension_without_inbox_row() {
        let dir = temp_app_dir();
        let source = dir.join("voice.wav");
        fs::write(&source, b"wav").unwrap();
        let queue = dir.join(SHARED_IMPORT_QUEUE);
        fs::write(&queue, serde_json::json!([source]).to_string()).unwrap();

        let state = test_state(&dir);
        let err = consume_shared_imports_from(&state).unwrap_err();
        assert!(err.contains("Only MP3"));
        assert!(state.db.list_inbox().unwrap().is_empty());
        assert!(!queue.exists());
    }
}