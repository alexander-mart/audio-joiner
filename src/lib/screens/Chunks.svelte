<script lang="ts">
  import { onMount } from "svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import TopicDropTarget from "$lib/components/TopicDropTarget.svelte";
  import {
    buildJoin,
    getSettings,
    listTopics,
    moveNoteToTopic,
    proposeChunksForTopic,
  } from "$lib/api.js";
  import { chunkDurationSec, formatDuration, segmentLabel, SILENCE_BETWEEN_SEC } from "$lib/format.js";
  import { chunkOverLimit } from "$lib/plan.js";
  import { useApp } from "$lib/app-context.svelte.js";
  import type { ChunkSegment, ProposedChunk, Topic } from "$lib/types.js";

  const app = useApp();

  let chunks = $state<ProposedChunk[]>([]);
  let limitMinutes = $state(29);
  let topics = $state<Topic[]>([]);
  let building = $state<number | null>(null);
  let message = $state<string | null>(null);

  const topicId = $derived(app.selectedTopicId);

  async function load() {
    if (!topicId) return;
    const settings = await getSettings();
    limitMinutes = settings.chunkLimitMinutes;
    topics = await listTopics();
    chunks = await proposeChunksForTopic(topicId);
  }

  onMount(() => void load());

  $effect(() => {
    void app.refreshKey;
    void topicId;
    void load();
  });

  function limitSec() {
    return limitMinutes * 60;
  }

  function segmentPayload(chunkId: string, seg: ChunkSegment, index: number): string {
    return JSON.stringify({
      type: "chunk-segment",
      noteId: seg.noteId,
      chunkId,
      index,
      topicId,
    });
  }

  function reorderLocal(chunkId: string, from: number, to: number) {
    chunks = chunks.map((c) => {
      if (c.id !== chunkId) return c;
      const segs = [...c.segments];
      const [moved] = segs.splice(from, 1);
      segs.splice(to, 0, moved);
      return { ...c, segments: segs };
    });
  }

  function onSegDragOver(e: DragEvent) {
    e.preventDefault();
  }

  function onSegDrop(e: DragEvent, chunkId: string, targetIndex: number) {
    e.preventDefault();
    const raw = e.dataTransfer?.getData("application/x-audio-joiner");
    if (!raw) return;
    try {
      const data = JSON.parse(raw) as {
        type?: string;
        chunkId?: string;
        index?: number;
      };
      if (data.type !== "chunk-segment" || data.chunkId !== chunkId || data.index == null) return;
      if (data.index === targetIndex) return;
      let to = targetIndex;
      if (data.index < to) to -= 1;
      reorderLocal(chunkId, data.index, to);
    } catch {
      /* ignore */
    }
  }

  async function handleBuild(index: number) {
    if (!topicId) return;
    const chunk = chunks[index];
    if (chunkOverLimit(chunk, limitMinutes)) return;
    building = index;
    message = null;
    try {
      await buildJoin(topicId, index, chunk.segments);
      message = `Join ${index + 1} queued. Output stays on device.`;
      app.bumpRefresh();
    } catch (e) {
      message = e instanceof Error ? e.message : "Build failed";
    } finally {
      building = null;
    }
  }

  async function handleMoveNote(noteId: string, targetId: string) {
    if (!topicId) return;
    await moveNoteToTopic(noteId, targetId);
    app.bumpRefresh();
    await load();
  }
</script>

{#if !topicId}
  <section class="p-6">
    <p class="text-muted-foreground text-sm">Open a topic to review chunks.</p>
    <Button class="mt-3" variant="outline" onclick={() => app.navigate("topics")}>Go to Topics</Button>
  </section>
{:else}
  <section class="flex flex-col gap-6 p-6 lg:flex-row">
    <div class="min-w-0 flex-1">
      <div class="mb-2 flex flex-wrap items-center gap-2">
        <h1 class="text-2xl font-semibold tracking-tight">Chunks</h1>
        <Button variant="ghost" size="sm" onclick={() => app.navigate("topic", topicId)}>Back to notes</Button>
      </div>
      <p class="text-muted-foreground mb-4 text-sm">
        Proposed layout follows note order. Reorder inside a chunk. Silence between notes ({SILENCE_BETWEEN_SEC}s)
        counts toward the {limitMinutes}-minute limit.
      </p>

      {#if message}
        <p class="mb-3 text-sm text-green-700" role="status">{message}</p>
      {/if}

      {#if chunks.length === 0}
        <p class="text-muted-foreground text-sm">Add notes to this topic to see chunk proposals.</p>
      {:else}
        <div class="flex flex-col gap-4">
          {#each chunks as chunk, chunkIndex (chunk.id)}
            {@const total = chunkDurationSec(chunk.segments)}
            {@const over = chunkOverLimit(chunk, limitMinutes)}
            <article class="border-border rounded-lg border p-4">
              <div class="mb-3 flex flex-wrap items-center justify-between gap-2">
                <h2 class="font-semibold">Chunk {chunkIndex + 1}</h2>
                <span
                  class="text-sm tabular-nums {over ? 'text-red-600 font-medium' : 'text-muted-foreground'}"
                >
                  {formatDuration(total)} / {formatDuration(limitSec())}
                </span>
              </div>
              <ul class="flex flex-col gap-2" role="list">
                {#each chunk.segments as seg, segIndex (seg.noteId + "-" + segIndex + "-" + (seg.pieceIndex ?? ""))}
                  <li
                    class="border-border bg-muted/40 flex items-center gap-2 rounded-md border px-3 py-2 text-sm"
                    draggable="true"
                    ondragstart={(e) => {
                      e.dataTransfer?.setData(
                        "application/x-audio-joiner",
                        segmentPayload(chunk.id, seg, segIndex),
                      );
                    }}
                    ondragover={onSegDragOver}
                    ondrop={(e) => onSegDrop(e, chunk.id, segIndex)}
                  >
                    <span class="text-muted-foreground cursor-grab select-none text-xs">⋮⋮</span>
                    <span class="min-w-0 flex-1">{segmentLabel(seg.title, seg.pieceIndex, seg.pieceTotal)}</span>
                    <span class="text-muted-foreground tabular-nums">{formatDuration(seg.durationSec)}</span>
                  </li>
                {/each}
              </ul>
              <Button
                class="mt-3"
                disabled={over || building === chunkIndex}
                onclick={() => handleBuild(chunkIndex)}
              >
                {#if over}
                  Over limit — fix layout first
                {:else if building === chunkIndex}
                  Building…
                {:else}
                  Build join
                {/if}
              </Button>
            </article>
          {/each}
        </div>
      {/if}
    </div>

    <aside class="w-full shrink-0 lg:w-64">
      <h2 class="mb-2 text-sm font-semibold">Move note to topic</h2>
      <p class="text-muted-foreground mb-2 text-xs">Drag a note row from Topic, or use targets below after selecting.</p>
      <div class="flex flex-col gap-2">
        {#each topics.filter((t) => t.id !== topicId) as t (t.id)}
          <TopicDropTarget topicId={t.id} topicName={t.name} onDropNote={(id) => handleMoveNote(id, t.id)} />
        {/each}
      </div>
    </aside>
  </section>
{/if}