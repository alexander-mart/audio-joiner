<script lang="ts">
  import { onMount } from "svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import { createTopic, listInbox, listNotes, listTopics } from "$lib/api.js";
  import { useApp } from "$lib/app-context.svelte.js";
  import type { Topic } from "$lib/types.js";

  const app = useApp();

  let topics = $state<Topic[]>([]);
  let noteCounts = $state<Record<string, number>>({});
  let inboxCount = $state(0);
  let newName = $state("");
  let error = $state<string | null>(null);

  async function load() {
    topics = await listTopics();
    inboxCount = (await listInbox()).length;
    const counts: Record<string, number> = {};
    await Promise.all(
      topics.map(async (t) => {
        counts[t.id] = (await listNotes(t.id)).length;
      }),
    );
    noteCounts = counts;
  }

  onMount(() => void load());

  $effect(() => {
    void app.refreshKey;
    void load();
  });

  async function addTopic() {
    const name = newName.trim();
    if (!name) return;
    error = null;
    try {
      const t = await createTopic(name);
      newName = "";
      app.bumpRefresh();
      app.navigate("topic", t.id);
    } catch (e) {
      error = e instanceof Error ? e.message : "Could not create topic";
    }
  }

  function openTopic(id: string) {
    app.navigate("topic", id);
  }
</script>

<section class="flex max-w-2xl flex-col gap-6 p-6">
  <div>
    <h1 class="text-2xl font-semibold tracking-tight">Topics</h1>
    <p class="text-muted-foreground text-sm">Voice notes are grouped by topic.</p>
    {#if inboxCount > 0}
      <p class="mt-1 text-sm text-amber-700">
        {inboxCount} file{inboxCount === 1 ? "" : "s"} waiting —
        <button type="button" class="underline" onclick={() => app.navigate("assign")}>Assign topic</button>
      </p>
    {/if}
  </div>

  {#if error}
    <p class="text-sm text-red-600" role="alert">{error}</p>
  {/if}

  <div class="flex gap-2">
    <input
      type="text"
      class="border-input bg-background flex-1 rounded-md border px-3 py-2 text-sm"
      placeholder="New topic name"
      bind:value={newName}
      onkeydown={(e) => e.key === "Enter" && addTopic()}
    />
    <Button onclick={addTopic} disabled={!newName.trim()} aria-label="Add topic">+</Button>
  </div>

  {#if topics.length === 0}
    <p class="text-muted-foreground text-sm">No topics yet. Add one above.</p>
  {:else}
    <ul class="flex flex-col gap-2" role="list">
      {#each topics as topic (topic.id)}
        <li>
          <button
            type="button"
            class="border-border hover:bg-accent w-full rounded-md border px-4 py-3 text-left"
            onclick={() => openTopic(topic.id)}
          >
            <span class="font-medium">{topic.name}</span>
            <span class="text-muted-foreground ml-2 text-sm">{noteCounts[topic.id] ?? 0} notes</span>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</section>