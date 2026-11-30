import type { AppSettings, InboxItem, Join, Note, Topic } from "../types.js";
import { proposeChunks } from "../plan.js";

const DEFAULT_SETTINGS: AppSettings = { chunkLimitMinutes: 29 };

function isoNow(): string {
  return new Date().toISOString();
}

function seed(): {
  topics: Topic[];
  notes: Note[];
  inbox: InboxItem[];
  joins: Join[];
  settings: AppSettings;
} {
  const topicA: Topic = {
    id: "topic-work",
    name: "Work memos",
    createdAt: "2026-11-20T10:00:00+01:00",
  };
  const topicB: Topic = {
    id: "topic-personal",
    name: "Personal",
    createdAt: "2026-11-22T08:00:00+01:00",
  };
  const notes: Note[] = [
    {
      id: "note-1",
      topicId: topicA.id,
      title: "Sprint planning",
      recordedAt: "2026-11-28T09:12:00+01:00",
      durationSec: 312,
      originalFilename: "20261128_091200.mp3",
      contentHash: "hash-sprint",
      copyPath: "/data/copies/note-1.mp3",
      sortOrder: 0,
    },
    {
      id: "note-2",
      topicId: topicA.id,
      title: "Client call",
      recordedAt: "2026-11-28T14:03:11+01:00",
      durationSec: 540,
      originalFilename: "20261128_140311.mp3",
      contentHash: "hash-client",
      copyPath: "/data/copies/note-2.mp3",
      sortOrder: 1,
    },
    {
      id: "note-3",
      topicId: topicB.id,
      title: "Grocery list",
      recordedAt: "2026-11-27T18:20:00+01:00",
      durationSec: 95,
      originalFilename: "20261127_182000.mp3",
      contentHash: "hash-grocery",
      copyPath: "/data/copies/note-3.mp3",
      sortOrder: 0,
    },
  ];
  return {
    topics: [topicA, topicB],
    notes,
    inbox: [
      {
        id: "inbox-1",
        originalFilename: "20261129_213400.mp3",
        copyPath: "/data/inbox/inbox-1.mp3",
        contentHash: "hash-inbox-1",
        title: "Evening recap",
        recordedAt: "2026-11-29T21:34:00+01:00",
        durationSec: 180,
      },
    ],
    joins: [
      {
        id: "join-1",
        topicId: topicB.id,
        topicName: topicB.name,
        builtAt: "2026-11-26T20:34:00+01:00",
        sortOrder: 0,
        parts: [
          {
            noteId: "note-old",
            title: "Weekend ideas",
            recordedAt: "2026-11-25T11:00:00+01:00",
            durationSec: 420,
          },
        ],
        outputMp3Path: "/data/joins/join-1.mp3",
        manifestMarkdown:
          "# Join 2026-11-26T20:34:00+01:00\n\n- 2026-11-25T11:00:00+01:00 — Weekend ideas",
      },
    ],
    settings: { ...DEFAULT_SETTINGS },
  };
}

let state = seed();

function nextSortOrder(topicId: string): number {
  const inTopic = state.notes.filter((n) => n.topicId === topicId);
  if (inTopic.length === 0) return 0;
  return Math.max(...inTopic.map((n) => n.sortOrder)) + 1;
}

export const mockStore = {
  async listTopics(): Promise<Topic[]> {
    return [...state.topics].sort(
      (a, b) => new Date(a.createdAt).getTime() - new Date(b.createdAt).getTime(),
    );
  },

  async createTopic(name: string): Promise<Topic> {
    const trimmed = name.trim();
    if (!trimmed) throw new Error("Topic name cannot be empty");
    const topic: Topic = { id: newId(), name: trimmed, createdAt: isoNow() };
    state.topics.push(topic);
    return topic;
  },

  async listNotes(topicId: string): Promise<Note[]> {
    return state.notes
      .filter((n) => n.topicId === topicId)
      .sort((a, b) => a.sortOrder - b.sortOrder);
  },

  async listInbox(): Promise<InboxItem[]> {
    return [...state.inbox];
  },

  async assignInboxToTopic(inboxIds: string[], topicId: string): Promise<void> {
    const topic = state.topics.find((t) => t.id === topicId);
    if (!topic) throw new Error("Topic not found");
    const moving = state.inbox.filter((i) => inboxIds.includes(i.id));
    for (const item of moving) {
      state.notes.push({
        id: newId(),
        topicId,
        title: item.title,
        recordedAt: item.recordedAt,
        durationSec: item.durationSec,
        originalFilename: item.originalFilename,
        contentHash: item.contentHash,
        copyPath: item.copyPath,
        sortOrder: nextSortOrder(topicId),
      });
    }
    state.inbox = state.inbox.filter((i) => !inboxIds.includes(i.id));
  },

  async createTopicAndAssign(inboxIds: string[], name: string): Promise<Topic> {
    const topic = await mockStore.createTopic(name);
    await mockStore.assignInboxToTopic(inboxIds, topic.id);
    return topic;
  },

  async reorderNotes(topicId: string, orderedNoteIds: string[]): Promise<void> {
    orderedNoteIds.forEach((id, index) => {
      const note = state.notes.find((n) => n.id === id && n.topicId === topicId);
      if (note) note.sortOrder = index;
    });
  },

  async moveNoteToTopic(noteId: string, targetTopicId: string): Promise<void> {
    const note = state.notes.find((n) => n.id === noteId);
    if (!note) throw new Error("Note not found");
    if (note.topicId === targetTopicId) return;
    note.topicId = targetTopicId;
    note.sortOrder = nextSortOrder(targetTopicId);
  },

  async deleteNote(noteId: string): Promise<void> {
    state.notes = state.notes.filter((n) => n.id !== noteId);
  },

  async getSettings(): Promise<AppSettings> {
    return { ...state.settings };
  },

  async setChunkLimitMinutes(minutes: number): Promise<void> {
    const m = Math.round(minutes);
    if (m < 1) throw new Error("Chunk limit must be at least 1 minute");
    state.settings.chunkLimitMinutes = m;
  },

  async listJoins(): Promise<Join[]> {
    return [...state.joins].sort(
      (a, b) => new Date(b.builtAt).getTime() - new Date(a.builtAt).getTime(),
    );
  },

  async deleteJoin(joinId: string): Promise<void> {
    state.joins = state.joins.filter((j) => j.id !== joinId);
  },

  async buildJoin(
    topicId: string,
    chunkIndex: number,
    layout?: { segments: import("../types.js").ChunkSegment[] },
  ): Promise<Join> {
    const settings = await mockStore.getSettings();
    const notes = await mockStore.listNotes(topicId);
    const chunks = proposeChunks(notes, settings.chunkLimitMinutes);
    const chunk = layout ?? chunks[chunkIndex];
    if (!chunk) throw new Error("Chunk not found");
    const topic = state.topics.find((t) => t.id === topicId);
    const builtAt = isoNow();
    const parts = (chunk.segments ?? []).map((s) => ({
      noteId: s.noteId,
      title: s.title,
      recordedAt: s.recordedAt,
      durationSec: s.durationSec,
      pieceIndex: s.pieceIndex,
      pieceTotal: s.pieceTotal,
    }));
    const manifestLines = parts.map(
      (p) => `- ${p.recordedAt} — ${p.title}${p.pieceIndex ? ` (${p.pieceIndex}/${p.pieceTotal})` : ""}`,
    );
    const join: Join = {
      id: newId(),
      topicId,
      topicName: topic?.name ?? "Unknown",
      builtAt,
      sortOrder: state.joins.length,
      parts,
      outputMp3Path: `/data/joins/${builtAt.replace(/[:.]/g, "-")}.mp3`,
      manifestMarkdown: `# Join ${builtAt}\n\n${manifestLines.join("\n")}`,
    };
    state.joins.push(join);
    return join;
  },

  /** Dev-only stand-in until Tauri ingests shared files. */
  async mockImportInbox(filename: string): Promise<void> {
    state.inbox.push({
      id: newId(),
      originalFilename: filename,
      copyPath: `/data/inbox/${filename}`,
      contentHash: `hash-${filename}`,
      title: filename.replace(/\.[^.]+$/, "").replace(/_/g, " "),
      recordedAt: isoNow(),
      durationSec: 120,
    });
  },
};

function newId(): string {
  return crypto.randomUUID();
}