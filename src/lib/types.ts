export interface Topic {
  id: string;
  name: string;
  createdAt: string;
}

export interface Note {
  id: string;
  topicId: string;
  title: string;
  recordedAt: string;
  durationSec: number;
  originalFilename: string;
  contentHash: string;
  copyPath: string;
  sortOrder: number;
}

export interface JoinPartSnapshot {
  noteId: string;
  title: string;
  recordedAt: string;
  durationSec: number;
  pieceIndex?: number;
  pieceTotal?: number;
}

export interface Join {
  id: string;
  topicId: string;
  topicName: string;
  builtAt: string;
  sortOrder: number;
  parts: JoinPartSnapshot[];
  outputMp3Path: string;
  manifestMarkdown: string;
}

export interface InboxItem {
  id: string;
  originalFilename: string;
  copyPath: string;
  contentHash: string;
  title: string;
  recordedAt: string;
  durationSec: number;
}

export interface AppSettings {
  chunkLimitMinutes: number;
}

export interface ChunkSegment {
  noteId: string;
  title: string;
  recordedAt: string;
  durationSec: number;
  pieceIndex?: number;
  pieceTotal?: number;
}

export interface ProposedChunk {
  id: string;
  segments: ChunkSegment[];
}