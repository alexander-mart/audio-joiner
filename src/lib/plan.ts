import type { ChunkSegment, Note, ProposedChunk } from "./types.js";
import { SILENCE_BETWEEN_SEC, chunkDurationSec } from "./format.js";

function newId(): string {
  return crypto.randomUUID();
}

function segmentFromNote(
  note: Note,
  durationSec: number,
  pieceIndex?: number,
  pieceTotal?: number,
): ChunkSegment {
  return {
    noteId: note.id,
    title: note.title,
    recordedAt: note.recordedAt,
    durationSec,
    pieceIndex,
    pieceTotal,
  };
}

/** Client-side chunk proposal (mirrors SPEC; integrate may switch to Rust planner). */
export function proposeChunks(notes: Note[], limitMinutes: number): ProposedChunk[] {
  const limitSec = limitMinutes * 60;
  const sorted = [...notes].sort((a, b) => a.sortOrder - b.sortOrder);
  const chunks: ProposedChunk[] = [];
  let open: ChunkSegment[] = [];

  const flushOpen = () => {
    if (open.length > 0) {
      chunks.push({ id: newId(), segments: [...open] });
      open = [];
    }
  };

  const tryAdd = (seg: ChunkSegment): boolean => {
    const trial = [...open, seg];
    if (chunkDurationSec(trial, SILENCE_BETWEEN_SEC) <= limitSec + 1e-6) {
      open = trial;
      return true;
    }
    return false;
  };

  for (const note of sorted) {
    let remaining = note.durationSec;

    if (remaining <= limitSec) {
      const seg = segmentFromNote(note, remaining);
      if (!tryAdd(seg)) {
        flushOpen();
        open = [seg];
      }
      continue;
    }

    flushOpen();
    const pieceTotal = Math.ceil(remaining / limitSec);
    let pieceIndex = 1;

    while (remaining > limitSec + 1e-6) {
      chunks.push({
        id: newId(),
        segments: [segmentFromNote(note, limitSec, pieceIndex, pieceTotal)],
      });
      remaining -= limitSec;
      pieceIndex += 1;
    }

    if (remaining > 1e-6) {
      open = [segmentFromNote(note, remaining, pieceIndex, pieceTotal)];
    }
  }

  flushOpen();
  return chunks;
}

export function chunkOverLimit(chunk: ProposedChunk, limitMinutes: number): boolean {
  return chunkDurationSec(chunk.segments, SILENCE_BETWEEN_SEC) > limitMinutes * 60 + 1e-6;
}

export { chunkDurationSec };