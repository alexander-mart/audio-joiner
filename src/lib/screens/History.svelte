<script lang="ts">
  import { onMount } from "svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import { deleteJoin, listJoins } from "$lib/api.js";
  import { formatDuration, formatRecordedAt, segmentLabel } from "$lib/format.js";
  import { useApp } from "$lib/app-context.svelte.js";
  import type { Join } from "$lib/types.js";

  const app = useApp();

  let joins = $state<Join[]>([]);
  let expanded = $state<Record<string, boolean>>({});

  async function load() {
    joins = await listJoins();
  }

  onMount(() => void load());

  $effect(() => {
    void app.refreshKey;
    void load();
  });

  function toggle(id: string) {
    expanded = { ...expanded, [id]: !expanded[id] };
  }

  async function remove(join: Join) {
    if (
      !confirm(
        `Delete this join from history? The built MP3 and manifest in the app folder are removed. Voice notes are not deleted.`,
      )
    ) {
      return;
    }
    await deleteJoin(join.id);
    app.bumpRefresh();
    await load();
  }
</script>

<section class="flex max-w-2xl flex-col gap-6 p-6">
  <div>
    <h1 class="text-2xl font-semibold tracking-tight">History</h1>
    <p class="text-muted-foreground text-sm">
      Past joins keep a snapshot of titles and dates, even if notes were renamed or moved later.
    </p>
  </div>

  {#if joins.length === 0}
    <p class="text-muted-foreground text-sm">No joins yet.</p>
  {:else}
    <ul class="flex flex-col gap-3" role="list">
      {#each joins as join (join.id)}
        <li class="border-border rounded-lg border p-4">
          <div class="flex flex-wrap items-start justify-between gap-2">
            <div>
              <p class="font-medium">{join.topicName}</p>
              <p class="text-muted-foreground text-sm">{formatRecordedAt(join.builtAt)}</p>
            </div>
            <div class="flex gap-2">
              <Button variant="outline" size="sm" onclick={() => toggle(join.id)}>
                {expanded[join.id] ? "Hide" : "Composition"}
              </Button>
              <Button variant="ghost" size="sm" class="text-red-600" onclick={() => remove(join)}>
                Delete join
              </Button>
            </div>
          </div>

          {#if expanded[join.id]}
            <ul class="mt-3 flex flex-col gap-1 border-t pt-3 text-sm" role="list">
              {#each join.parts as part}
                <li class="flex justify-between gap-2">
                  <span>
                    {formatRecordedAt(part.recordedAt)} — {segmentLabel(
                      part.title,
                      part.pieceIndex,
                      part.pieceTotal,
                    )}
                  </span>
                  <span class="text-muted-foreground tabular-nums">{formatDuration(part.durationSec)}</span>
                </li>
              {/each}
            </ul>
            <pre class="text-muted-foreground mt-3 overflow-x-auto rounded-md bg-muted/40 p-2 text-xs">{join.manifestMarkdown}</pre>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</section>