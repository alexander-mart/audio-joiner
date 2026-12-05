import { invoke } from "@tauri-apps/api/core";
import { isAndroidWebView } from "$lib/platform.js";
import type {
  AppSettings,
  ChunkSegment,
  InboxItem,
  Join,
  Note,
  ProposedChunk,
  Topic,
} from "./types.js";

export function invokeErrorMessage(e: unknown, fallback: string): string {
  if (typeof e === "string" && e.trim()) return e;
  if (e instanceof Error && e.message) return e.message;
  return fallback;
}

export async function listTopics(): Promise<Topic[]> {
  return invoke<Topic[]>("list_topics");
}

export async function createTopic(name: string): Promise<Topic> {
  return invoke<Topic>("create_topic", { name });
}

export async function listNotes(topicId: string): Promise<Note[]> {
  return invoke<Note[]>("list_notes", { topicId });
}

export async function listInbox(): Promise<InboxItem[]> {
  return invoke<InboxItem[]>("list_inbox");
}

export async function assignInboxToTopic(inboxIds: string[], topicId: string): Promise<void> {
  return invoke<void>("assign_inbox_to_topic", { inboxIds, topicId });
}

export async function createTopicAndAssign(inboxIds: string[], name: string): Promise<Topic> {
  return invoke<Topic>("create_topic_and_assign", { inboxIds, name });
}

export async function reorderNotes(topicId: string, orderedNoteIds: string[]): Promise<void> {
  return invoke<void>("reorder_notes", { topicId, orderedNoteIds });
}

export async function moveNoteToTopic(noteId: string, targetTopicId: string): Promise<void> {
  return invoke<void>("move_note_to_topic", { noteId, targetTopicId });
}

export async function deleteNote(noteId: string): Promise<void> {
  return invoke<void>("delete_note", { noteId });
}

export async function getSettings(): Promise<AppSettings> {
  return invoke<AppSettings>("get_settings");
}

export async function setChunkLimitMinutes(minutes: number): Promise<void> {
  return invoke<void>("set_chunk_limit_minutes", { minutes });
}

export async function proposeChunksForTopic(topicId: string): Promise<ProposedChunk[]> {
  return invoke<ProposedChunk[]>("propose_chunks", { topicId });
}

export async function listJoins(): Promise<Join[]> {
  return invoke<Join[]>("list_joins");
}

export async function deleteJoin(joinId: string): Promise<void> {
  return invoke<void>("delete_join", { joinId });
}

export async function buildJoin(
  topicId: string,
  chunkIndex: number,
  segments?: ChunkSegment[],
): Promise<Join> {
  return invoke<Join>("build_join", { topicId, chunkIndex, segments });
}

export async function importFiles(paths: string[]): Promise<InboxItem[]> {
  // Android has no ffprobe. MediaExtractor measures each file before Rust stores it.
  if (isAndroidWebView() && paths.length > 0) {
    const durationsMs: number[] = [];
    for (const path of paths) {
      const probe = await invoke<{ durationMs: number }>(
        "plugin:audio-joiner|decodeProbeDuration",
        { path },
      );
      durationsMs.push(probe.durationMs);
    }
    return invoke<InboxItem[]>("import_files", { paths, durationsMs });
  }
  return invoke<InboxItem[]>("import_files", { paths });
}

/** Reads the on-disk share queue, imports those files, and clears the queue. */
export async function consumeSharedImports(): Promise<InboxItem[]> {
  return invoke<InboxItem[]>("consume_shared_imports");
}

/** Opens the system document picker on Android; returns local paths ready for `importFiles`. */
export async function pickAudioFilesFromDevice(): Promise<string[]> {
  return invoke<string[]>("plugin:audio-joiner|pickAudioFiles");
}

export async function updateNote(
  noteId: string,
  patch: { title?: string; recordedAt?: string },
): Promise<{ id: string; title: string; recordedAt: string }> {
  return invoke("update_note", {
    noteId,
    title: patch.title,
    recordedAt: patch.recordedAt,
  });
}