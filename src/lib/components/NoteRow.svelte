<script lang="ts">
  import type { Note } from "$lib/types.js";
  import { formatDuration } from "$lib/format.js";
  import { Button } from "$lib/components/ui/button/index.js";

  interface Props {
    note: Note;
    draggable?: boolean;
    dragPayload?: string;
    onDelete?: () => void;
    compact?: boolean;
    editable?: boolean;
    onSaveTitle?: (title: string) => void | Promise<void>;
    onSaveRecordedAt?: (recordedAt: string) => void | Promise<void>;
  }

  let {
    note,
    draggable = false,
    dragPayload,
    onDelete,
    compact = false,
    editable = false,
    onSaveTitle,
    onSaveRecordedAt,
  }: Props = $props();

  let titleDraft = $state("");
  let recordedAtDraft = $state("");

  $effect(() => {
    titleDraft = note.title;
    recordedAtDraft = note.recordedAt;
  });

  function onHandleDragStart(e: DragEvent) {
    if (!draggable || !dragPayload) return;
    e.dataTransfer?.setData("application/x-audio-joiner", dragPayload);
    e.dataTransfer!.effectAllowed = "move";
  }

  function stopRowDrag(e: DragEvent) {
    e.stopPropagation();
  }

  async function commitTitle() {
    const t = titleDraft.trim();
    if (!t || t === note.title) {
      titleDraft = note.title;
      return;
    }
    try {
      await onSaveTitle?.(t);
    } catch {
      titleDraft = note.title;
    }
  }

  async function commitRecordedAt() {
    const v = recordedAtDraft.trim();
    if (v === note.recordedAt) return;
    try {
      await onSaveRecordedAt?.(v);
    } catch {
      recordedAtDraft = note.recordedAt;
    }
  }

  function onTitleKeydown(e: KeyboardEvent) {
    if (e.key === "Enter") {
      e.preventDefault();
      (e.currentTarget as HTMLInputElement).blur();
    }
  }

  function onRecordedAtKeydown(e: KeyboardEvent) {
    if (e.key === "Enter") {
      e.preventDefault();
      (e.currentTarget as HTMLInputElement).blur();
    }
  }
</script>

<div
  class="border-border bg-card flex items-start gap-2 rounded-md border px-3 py-2"
  role="listitem"
>
  {#if draggable}
    <span
      class="text-muted-foreground mt-1 cursor-grab select-none text-xs"
      aria-hidden="true"
      title="Drag to reorder or move"
      draggable={true}
      ondragstart={onHandleDragStart}
    >⋮⋮</span>
  {/if}
  <div class="min-w-0 flex-1">
    {#if editable}
      <div class="flex flex-col gap-2">
        <div class="flex flex-wrap items-baseline justify-between gap-2">
          <input
            type="text"
            class="border-input bg-background w-full min-w-0 flex-1 rounded-md border px-3 py-2 text-sm font-medium"
            bind:value={titleDraft}
            onblur={() => void commitTitle()}
            onkeydown={onTitleKeydown}
            ondragstart={stopRowDrag}
            aria-label="Note title"
          />
          <span class="text-muted-foreground text-sm tabular-nums">{formatDuration(note.durationSec)}</span>
        </div>
        {#if !compact}
          <input
            type="text"
            class="border-input bg-background w-full rounded-md border px-3 py-2 text-sm"
            bind:value={recordedAtDraft}
            onblur={() => void commitRecordedAt()}
            onkeydown={onRecordedAtKeydown}
            ondragstart={stopRowDrag}
            aria-label="Recorded at"
          />
        {/if}
      </div>
    {:else}
      <div class="flex flex-wrap items-baseline justify-between gap-2">
        <span class="font-medium">{note.title}</span>
        <span class="text-muted-foreground text-sm tabular-nums">{formatDuration(note.durationSec)}</span>
      </div>
      {#if !compact}
        <p class="text-muted-foreground truncate text-xs">{note.recordedAt}</p>
      {/if}
    {/if}
  </div>
  {#if onDelete}
    <Button variant="ghost" size="sm" class="shrink-0 text-red-600" onclick={onDelete}>
      Delete
    </Button>
  {/if}
</div>