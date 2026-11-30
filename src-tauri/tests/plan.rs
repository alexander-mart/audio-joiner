//! Integration tests for chunk planning (require `pub mod plan` in lib.rs).

use audio_joiner_lib::plan::{
    chunk_limit_from_minutes, part_display_title, ChunkPlanner, DEFAULT_CHUNK_LIMIT_MINUTES,
    DEFAULT_CHUNK_LIMIT_SECS, PlanningNote, SILENCE_BETWEEN_NOTES_SECS, SplitPiece,
};

fn note(id: &str, title: &str, duration_secs: f64) -> PlanningNote {
    PlanningNote {
        id: id.to_string(),
        title: title.to_string(),
        duration_secs,
    }
}

#[test]
fn default_limit_is_29_minutes() {
    assert_eq!(DEFAULT_CHUNK_LIMIT_MINUTES, 29);
    assert!((DEFAULT_CHUNK_LIMIT_SECS - 29.0 * 60.0).abs() < 1e-9);
    assert!((chunk_limit_from_minutes(29) - DEFAULT_CHUNK_LIMIT_SECS).abs() < 1e-9);
    assert!((SILENCE_BETWEEN_NOTES_SECS - 0.4).abs() < 1e-9);
}

#[test]
fn empty_notes_yield_no_chunks() {
    let planner = ChunkPlanner::default();
    assert!(planner.plan(&[]).is_empty());
}

#[test]
fn single_short_note_is_one_open_chunk() {
    let planner = ChunkPlanner::default();
    let chunks = planner.plan(&[note("a", "One", 120.0)]);
    assert_eq!(chunks.len(), 1);
    assert!(!chunks[0].closed);
    assert_eq!(chunks[0].parts.len(), 1);
    assert!((chunks[0].total_duration_secs - 120.0).abs() < 1e-6);
}

#[test]
fn short_notes_pack_with_silence_gaps() {
    let limit = 100.0;
    let planner = ChunkPlanner::with_silence_gap(limit, 0.4);
    // 40 + 0.4 + 40 + 0.4 + 40 = 120.8 > 100 → third note starts a new chunk
    let chunks = planner.plan(&[
        note("a", "A", 40.0),
        note("b", "B", 40.0),
        note("c", "C", 40.0),
    ]);
    assert_eq!(chunks.len(), 2);
    assert_eq!(chunks[0].parts.len(), 2);
    assert!((chunks[0].total_duration_secs - (40.0 + 0.4 + 40.0)).abs() < 1e-6);
    assert!(chunks[0].closed);
    assert_eq!(chunks[1].parts.len(), 1);
    assert!(!chunks[1].closed);
}

#[test]
fn long_note_splits_on_exact_limit_without_mixing() {
    let limit = 60.0;
    let planner = ChunkPlanner::with_silence_gap(limit, 0.4);
    let chunks = planner.plan(&[note("long", "Meeting", 150.0)]);

    assert_eq!(chunks.len(), 3);
    for (i, chunk) in chunks.iter().enumerate() {
        assert!(chunk.closed, "chunk {i} should be closed");
        assert_eq!(chunk.parts.len(), 1, "full pieces are never mixed");
        assert!((chunk.total_duration_secs - limit).abs() < 1e-6);
    }

    assert_eq!(chunks[0].parts[0].piece, Some(SplitPiece { index: 1, total: 3 }));
    assert_eq!(chunks[1].parts[0].piece, Some(SplitPiece { index: 2, total: 3 }));
    assert_eq!(chunks[2].parts[0].piece, Some(SplitPiece { index: 3, total: 3 }));
    assert!((chunks[2].parts[0].duration_secs - 30.0).abs() < 1e-6);
    assert!(!chunks[2].closed);
}

#[test]
fn long_note_closes_prior_open_chunk() {
    let limit = 100.0;
    let planner = ChunkPlanner::with_silence_gap(limit, 0.4);
    let chunks = planner.plan(&[
        note("s", "Short", 30.0),
        note("l", "Long", 250.0),
    ]);

    assert!(chunks[0].closed);
    assert_eq!(chunks[0].parts.len(), 1);
    assert_eq!(chunks[0].parts[0].note_id, "s");

    assert_eq!(chunks[1].parts[0].note_id, "l");
    assert_eq!(chunks[1].parts[0].piece, Some(SplitPiece { index: 1, total: 3 }));
    assert!(chunks[1].closed);
}

#[test]
fn exact_multiple_has_no_open_tail() {
    let limit = 50.0;
    let planner = ChunkPlanner::new(limit);
    let chunks = planner.plan(&[note("x", "Exact", 100.0)]);
    assert_eq!(chunks.len(), 2);
    assert!(chunks[0].closed && chunks[1].closed);
    assert_eq!(chunks[0].parts[0].piece, Some(SplitPiece { index: 1, total: 2 }));
    assert_eq!(chunks[1].parts[0].piece, Some(SplitPiece { index: 2, total: 2 }));
}

#[test]
fn remainder_open_chunk_accepts_following_shorts() {
    let limit = 100.0;
    let planner = ChunkPlanner::with_silence_gap(limit, 0.4);
    let chunks = planner.plan(&[
        note("l", "Long", 130.0),
        note("s", "Tail helper", 10.0),
    ]);

    let last = chunks.last().expect("open tail chunk");
    assert!(!last.closed);
    assert_eq!(last.parts.len(), 2);
    assert_eq!(last.parts[0].note_id, "l");
    assert_eq!(last.parts[1].note_id, "s");
    assert!((last.total_duration_secs - (30.0 + 0.4 + 10.0)).abs() < 1e-6);
}

#[test]
fn piece_display_title() {
    assert_eq!(part_display_title("Grocery", None), "Grocery");
    assert_eq!(
        part_display_title("Grocery", Some(&SplitPiece { index: 2, total: 3 })),
        "Grocery 2/3"
    );
}

#[test]
fn order_follows_input() {
    let planner = ChunkPlanner::with_silence_gap(1_000.0, 0.4);
    let chunks = planner.plan(&[
        note("1", "First", 10.0),
        note("2", "Second", 20.0),
        note("3", "Third", 30.0),
    ]);
    assert_eq!(chunks.len(), 1);
    let ids: Vec<_> = chunks[0].parts.iter().map(|p| p.note_id.as_str()).collect();
    assert_eq!(ids, vec!["1", "2", "3"]);
}

#[test]
fn packed_shorts_stay_within_limit() {
    let limit = 100.0;
    let planner = ChunkPlanner::with_silence_gap(limit, 0.4);
    let chunks = planner.plan(&[
        note("a", "A", 40.0),
        note("b", "B", 40.0),
    ]);
    assert_eq!(chunks.len(), 1);
    assert!(!chunks[0].is_over_limit(limit));
    assert!(!chunks[0].closed);
}

#[test]
fn is_over_limit_flags_excess() {
    let limit = 50.0;
    let mut chunk = planner_short_chunk_at(55.0);
    assert!(chunk.is_over_limit(limit));
    chunk.total_duration_secs = 50.0;
    assert!(!chunk.is_over_limit(limit));
}

fn planner_short_chunk_at(total: f64) -> audio_joiner_lib::plan::ProposedChunk {
    use audio_joiner_lib::plan::{ChunkPart, ProposedChunk};
    ProposedChunk {
        closed: false,
        total_duration_secs: total,
        parts: vec![ChunkPart {
            note_id: "x".into(),
            title: "X".into(),
            offset_secs: 0.0,
            duration_secs: total,
            piece: None,
        }],
    }
}