//! Chunk layout planner: default 29-minute limit, ~0.4 s silence between notes.

use serde::{Deserialize, Serialize};

/// Default chunk length in whole minutes (SPEC).
pub const DEFAULT_CHUNK_LIMIT_MINUTES: u32 = 29;

/// Default chunk length in seconds.
pub const DEFAULT_CHUNK_LIMIT_SECS: f64 = DEFAULT_CHUNK_LIMIT_MINUTES as f64 * 60.0;

/// Silence inserted between notes in a chunk; counts toward the limit.
pub const SILENCE_BETWEEN_NOTES_SECS: f64 = 0.4;

const EPS: f64 = 1e-6;

/// Input note for planning (topic order is the slice order).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlanningNote {
    pub id: String,
    pub title: String,
    pub duration_secs: f64,
}

/// Label for a segment of a long note (e.g. 2/3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SplitPiece {
    pub index: u32,
    pub total: u32,
}

/// One segment placed into a chunk.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChunkPart {
    pub note_id: String,
    pub title: String,
    pub offset_secs: f64,
    pub duration_secs: f64,
    pub piece: Option<SplitPiece>,
}

/// Proposed chunk: open chunks may still accept more short notes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProposedChunk {
    pub closed: bool,
    pub parts: Vec<ChunkPart>,
    pub total_duration_secs: f64,
}

impl ProposedChunk {
    pub fn is_over_limit(&self, limit_secs: f64) -> bool {
        self.total_duration_secs > limit_secs + EPS
    }
}

/// Builds chunk layout from ordered notes.
#[derive(Debug, Clone)]
pub struct ChunkPlanner {
    limit_secs: f64,
    silence_secs: f64,
}

impl Default for ChunkPlanner {
    fn default() -> Self {
        Self {
            limit_secs: DEFAULT_CHUNK_LIMIT_SECS,
            silence_secs: SILENCE_BETWEEN_NOTES_SECS,
        }
    }
}

impl ChunkPlanner {
    pub fn new(limit_secs: f64) -> Self {
        Self {
            limit_secs,
            silence_secs: SILENCE_BETWEEN_NOTES_SECS,
        }
    }

    pub fn with_silence_gap(limit_secs: f64, silence_secs: f64) -> Self {
        Self {
            limit_secs,
            silence_secs,
        }
    }

    pub fn limit_secs(&self) -> f64 {
        self.limit_secs
    }

    pub fn silence_secs(&self) -> f64 {
        self.silence_secs
    }

    /// Plan chunks for notes in topic order.
    pub fn plan(&self, notes: &[PlanningNote]) -> Vec<ProposedChunk> {
        let mut out = Vec::new();
        let mut open = OpenAccumulator::new(self.silence_secs);

        for note in notes {
            if note.duration_secs <= self.limit_secs + EPS {
                self.plan_short(note, &mut open, &mut out);
            } else {
                self.plan_long(note, &mut open, &mut out);
            }
        }

        if !open.parts.is_empty() {
            out.push(open.into_chunk(false));
        }

        out
    }

    fn plan_short(
        &self,
        note: &PlanningNote,
        open: &mut OpenAccumulator,
        out: &mut Vec<ProposedChunk>,
    ) {
        let gap = open.gap_before_push();
        let projected = open.total_duration_secs + gap + note.duration_secs;

        if projected <= self.limit_secs + EPS {
            open.push(note, 0.0, note.duration_secs, None);
            return;
        }

        if !open.parts.is_empty() {
            out.push(open.drain_closed());
        }

        open.push(note, 0.0, note.duration_secs, None);
    }

    fn plan_long(
        &self,
        note: &PlanningNote,
        open: &mut OpenAccumulator,
        out: &mut Vec<ProposedChunk>,
    ) {
        if !open.parts.is_empty() {
            out.push(open.drain_closed());
        }

        let total_pieces = piece_total_for_duration(note.duration_secs, self.limit_secs);
        let mut offset = 0.0;
        let mut piece_index: u32 = 0;

        while offset + self.limit_secs <= note.duration_secs + EPS {
            piece_index += 1;
            let part = ChunkPart {
                note_id: note.id.clone(),
                title: note.title.clone(),
                offset_secs: offset,
                duration_secs: self.limit_secs,
                piece: Some(SplitPiece {
                    index: piece_index,
                    total: total_pieces,
                }),
            };
            out.push(ProposedChunk {
                closed: true,
                total_duration_secs: self.limit_secs,
                parts: vec![part],
            });
            offset += self.limit_secs;
        }

        let remainder = note.duration_secs - offset;
        if remainder > EPS {
            piece_index += 1;
            open.push(
                note,
                offset,
                remainder,
                Some(SplitPiece {
                    index: piece_index,
                    total: total_pieces,
                }),
            );
        }
    }
}

/// User-visible title for a chunk row (English UI).
pub fn part_display_title(title: &str, piece: Option<&SplitPiece>) -> String {
    match piece {
        Some(p) => format!("{} {}/{}", title, p.index, p.total),
        None => title.to_string(),
    }
}

/// Convert whole minutes from settings to seconds.
pub fn chunk_limit_from_minutes(minutes: u32) -> f64 {
    minutes as f64 * 60.0
}

fn piece_total_for_duration(duration_secs: f64, limit_secs: f64) -> u32 {
    debug_assert!(duration_secs > limit_secs + EPS);
    let full = (duration_secs / limit_secs).floor() as u32;
    let remainder = duration_secs - full as f64 * limit_secs;
    if remainder > EPS {
        full + 1
    } else {
        full.max(1)
    }
}

fn chunk_total_duration(parts: &[ChunkPart], silence_secs: f64) -> f64 {
    if parts.is_empty() {
        return 0.0;
    }
    let audio: f64 = parts.iter().map(|p| p.duration_secs).sum();
    let gaps = (parts.len().saturating_sub(1)) as f64 * silence_secs;
    audio + gaps
}

struct OpenAccumulator {
    silence_secs: f64,
    parts: Vec<ChunkPart>,
    total_duration_secs: f64,
}

impl OpenAccumulator {
    fn new(silence_secs: f64) -> Self {
        Self {
            silence_secs,
            parts: Vec::new(),
            total_duration_secs: 0.0,
        }
    }

    fn gap_before_push(&self) -> f64 {
        if self.parts.is_empty() {
            0.0
        } else {
            self.silence_secs
        }
    }

    fn push(
        &mut self,
        note: &PlanningNote,
        offset_secs: f64,
        duration_secs: f64,
        piece: Option<SplitPiece>,
    ) {
        self.total_duration_secs += self.gap_before_push() + duration_secs;
        self.parts.push(ChunkPart {
            note_id: note.id.clone(),
            title: note.title.clone(),
            offset_secs,
            duration_secs,
            piece,
        });
    }

    fn drain_closed(&mut self) -> ProposedChunk {
        let parts = std::mem::take(&mut self.parts);
        let total_duration_secs = chunk_total_duration(&parts, self.silence_secs);
        self.total_duration_secs = 0.0;
        ProposedChunk {
            closed: true,
            parts,
            total_duration_secs,
        }
    }

    fn into_chunk(self, closed: bool) -> ProposedChunk {
        let total_duration_secs = chunk_total_duration(&self.parts, self.silence_secs);
        ProposedChunk {
            closed,
            parts: self.parts,
            total_duration_secs,
        }
    }
}