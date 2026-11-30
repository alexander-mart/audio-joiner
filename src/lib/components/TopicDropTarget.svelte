<script lang="ts">
  interface Props {
    topicId: string;
    topicName: string;
    onDropNote: (noteId: string) => void;
    class?: string;
  }

  let { topicId, topicName, onDropNote, class: className = "" }: Props = $props();

  let over = $state(false);

  function parseNoteId(e: DragEvent): string | null {
    const raw = e.dataTransfer?.getData("application/x-audio-joiner");
    if (!raw) return null;
    try {
      const data = JSON.parse(raw) as { type?: string; noteId?: string; topicId?: string };
      if ((data.type === "note" || data.type === "chunk-segment") && data.noteId) {
        return data.noteId;
      }
    } catch {
      return null;
    }
    return null;
  }

  function onDragOver(e: DragEvent) {
    e.preventDefault();
    over = true;
    e.dataTransfer!.dropEffect = "move";
  }

  function onDragLeave() {
    over = false;
  }

  function onDrop(e: DragEvent) {
    e.preventDefault();
    over = false;
    const noteId = parseNoteId(e);
    if (noteId) onDropNote(noteId);
  }
</script>

<div
  class="rounded-md border border-dashed px-3 py-2 text-sm transition-colors {over
    ? 'border-primary bg-accent'
    : 'border-border bg-muted/30'} {className}"
  data-topic-id={topicId}
  ondragover={onDragOver}
  ondragleave={onDragLeave}
  ondrop={onDrop}
  role="region"
  aria-label={`Drop notes onto ${topicName}`}
>
  <span class="font-medium">{topicName}</span>
  <span class="text-muted-foreground ml-2 text-xs">Drop a note here to move</span>
</div>