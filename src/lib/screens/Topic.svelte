<script lang="ts">
  import { onMount } from "svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import NoteRow from "$lib/components/NoteRow.svelte";
  import TopicDropTarget from "$lib/components/TopicDropTarget.svelte";
  import {
    deleteNote,
    invokeErrorMessage,
    listNotes,
    listTopics,
    moveNoteToTopic,
    reorderNotes,
    updateNote,
  } from "$lib/api.js";
  import { useApp } from "$lib/app-context.svelte.js";
  import type { Note, Topic } from "$lib/types.js";

  const app = useApp();

  let notes = $state<Note[]>([]);
  let topics = $state<Topic[]>([]);
  let topicName = $state("");
  let dragOverIndex = $state<number | null>(null);
  let error = $state<string | null>(null);

  const topicId = $derived(app.selectedTopicId);

  async function load() {
    if (!topicId) return;
    error = null;
    const allTopics = await listTopics();
    topics = allTopics;
    const current = allTopics.find((t) => t.id === topicId);
    topicName = current?.name ?? "Topic";
    notes = await listNotes(topicId);
  }

  onMount(() => void load());

  $effect(() => {
    void app.refreshKey;
    void topicId;
    void load();
  });

  function notePayload(note: Note): string {
    return JSON.stringify({ type: "note", noteId: note.id, topicId: note.topicId });
  }

  async function persistOrder(next: Note[]) {
    if (!topicId) return;
    notes = next;
    try {
      await reorderNotes(
        topicId,
        next.map((n) => n.id),
      );
    } catch (e) {
      error = invokeErrorMessage(e, "Could not reorder notes");
      await load();
    }
  }

  function onRowDragOver(e: DragEvent, index: number) {
    e.preventDefault();
    dragOverIndex = index;
  }

  function onListDragLeave() {
    dragOverIndex = null;
  }

  async function onRowDrop(e: DragEvent, targetIndex: number) {
    e.preventDefault();
    dragOverIndex = null;
    const raw = e.dataTransfer?.getData("application/x-audio-joiner");
    if (!raw) return;
    try {
      const data = JSON.parse(raw) as { type?: string; noteId?: string; topicId?: string };
      if (data.type !== "note" || !data.noteId || !topicId) return;
      if (data.topicId !== topicId) return;
      const from = notes.findIndex((n) => n.id === data.noteId);
      if (from < 0) return;
      const next = [...notes];
      const [moved] = next.splice(from, 1);
      let insertAt = targetIndex;
      if (from < insertAt) insertAt -= 1;
      next.splice(insertAt, 0, moved);
      await persistOrder(next);
    } catch {
      /* ignore bad payload */
    }
  }

  async function handleMove(noteId: string, targetId: string) {
    if (!topicId || targetId === topicId) return;
    error = null;
    try {
      await moveNoteToTopic(noteId, targetId);
      app.bumpRefresh();
      await load();
    } catch (e) {
      error = invokeErrorMessage(e, "Could not move note");
    }
  }

  async function removeNote(note: Note) {
    if (!confirm(`Delete note “${note.title}” from this app? The original recording file is not removed.`)) {
      return;
    }
    error = null;
    try {
      await deleteNote(note.id);
      app.bumpRefresh();
      await load();
    } catch (e) {
      error = invokeErrorMessage(e, "Could not delete note");
    }
  }

  async function saveNoteTitle(noteId: string, title: string) {
    error = null;
    try {
      const updated = await updateNote(noteId, { title });
      notes = notes.map((n) =>
        n.id === noteId ? { ...n, title: updated.title, recordedAt: updated.recordedAt } : n,
      );
    } catch (e) {
      error = invokeErrorMessage(e, "Could not update title");
      throw e;
    }
  }

  async function saveNoteRecordedAt(noteId: string, recordedAt: string) {
    error = null;
    try {
      const updated = await updateNote(noteId, { recordedAt });
      notes = notes.map((n) =>
        n.id === noteId ? { ...n, title: updated.title, recordedAt: updated.recordedAt } : n,
      );
    } catch (e) {
      error = invokeErrorMessage(e, "Could not update recorded date");
      throw e;
    }
  }
</script>

{#if !topicId}
  <section class="p-6">
    <p class="text-muted-foreground text-sm">Select a topic from the Topics screen.</p>
    <Button class="mt-3" variant="outline" onclick={() => app.navigate("topics")}>Go to Topics</Button>
  </section>
{:else}
  <section class="flex flex-col gap-6 p-6 lg:flex-row">
    <div class="min-w-0 flex-1">
      <div class="mb-4 flex flex-wrap items-center gap-2">
        <h1 class="text-2xl font-semibold tracking-tight">{topicName}</h1>
        <Button variant="outline" size="sm" onclick={() => app.navigate("chunks", topicId)}>
          Chunks
        </Button>
        <Button variant="ghost" size="sm" onclick={() => app.navigate("topics")}>All topics</Button>
      </div>

      {#if error}
        <p class="text-sm text-red-600" role="alert">{error}</p>
      {/if}

      <p class="text-muted-foreground mb-3 text-sm">
        Drag to reorder. Drag onto another topic on the right to move a note (and its place in future joins).
      </p>

      {#if notes.length === 0}
        <p class="text-muted-foreground text-sm">No notes in this topic yet.</p>
      {:else}
        <div class="flex flex-col gap-2" role="list" ondragleave={onListDragLeave}>
          {#each notes as note, index (note.id)}
            <div
              class="rounded-md {dragOverIndex === index ? 'ring-primary ring-2' : ''}"
              ondragover={(e) => onRowDragOver(e, index)}
              ondrop={(e) => onRowDrop(e, index)}
              role="presentation"
            >
              <NoteRow
                {note}
                draggable
                editable
                dragPayload={notePayload(note)}
                onDelete={() => removeNote(note)}
                onSaveTitle={(title) => saveNoteTitle(note.id, title)}
                onSaveRecordedAt={(recordedAt) => saveNoteRecordedAt(note.id, recordedAt)}
              />
            </div>
          {/each}
        </div>
      {/if}
    </div>

    <aside class="w-full shrink-0 lg:w-64">
      <h2 class="mb-2 text-sm font-semibold">Move to topic</h2>
      <div class="flex flex-col gap-2">
        {#each topics.filter((t) => t.id !== topicId) as t (t.id)}
          <TopicDropTarget topicId={t.id} topicName={t.name} onDropNote={(id) => handleMove(id, t.id)} />
        {/each}
        {#if topics.length <= 1}
          <p class="text-muted-foreground text-xs">Create another topic to move notes.</p>
        {/if}
      </div>
    </aside>
  </section>
{/if}