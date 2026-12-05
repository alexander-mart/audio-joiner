<script lang="ts">
  import { Button } from "$lib/components/ui/button/index.js";
  import AssignTopic from "$lib/screens/AssignTopic.svelte";
  import Chunks from "$lib/screens/Chunks.svelte";
  import History from "$lib/screens/History.svelte";
  import Settings from "$lib/screens/Settings.svelte";
  import Topic from "$lib/screens/Topic.svelte";
  import Topics from "$lib/screens/Topics.svelte";
  import { setAppContext, type AppScreen } from "$lib/app-context.svelte.js";
  import { consumeSharedImports, invokeErrorMessage } from "$lib/api.js";
  import { setShareImportError } from "$lib/share-status.svelte.js";
  import { onMount } from "svelte";

  let screen = $state<AppScreen>("topics");
  let selectedTopicId = $state<string | null>(null);
  let refreshKey = $state(0);

  function navigate(next: AppScreen, topicId?: string | null) {
    screen = next;
    if (topicId !== undefined) {
      selectedTopicId = topicId;
    }
    if (next === "topics" || next === "assign" || next === "settings" || next === "history") {
      // keep topic id for quick return to topic/chunks
    }
  }

  function bumpRefresh() {
    refreshKey += 1;
  }

  async function consumeShares() {
    try {
      const items = await consumeSharedImports();
      setShareImportError(null);
      if (items.length > 0) {
        navigate("assign");
        bumpRefresh();
      }
    } catch (e) {
      setShareImportError(invokeErrorMessage(e, "Could not import shared files"));
      navigate("assign");
    }
  }

  onMount(() => {
    void consumeShares();
    const onVisible = () => {
      if (document.visibilityState === "visible") void consumeShares();
    };
    document.addEventListener("visibilitychange", onVisible);
    return () => document.removeEventListener("visibilitychange", onVisible);
  });

  setAppContext({
    navigate,
    get selectedTopicId() {
      return selectedTopicId;
    },
    get refreshKey() {
      return refreshKey;
    },
    bumpRefresh,
  });

  const nav: { id: AppScreen; label: string }[] = [
    { id: "assign", label: "Assign" },
    { id: "topics", label: "Topics" },
    { id: "topic", label: "Topic" },
    { id: "chunks", label: "Chunks" },
    { id: "settings", label: "Settings" },
    { id: "history", label: "History" },
  ];
</script>

<div class="flex min-h-screen flex-col">
  <header
    class="border-border flex flex-wrap items-center gap-2 border-b px-4 py-3"
  >
    <span class="mr-2 text-sm font-semibold">Audio Joiner</span>
    {#each nav as item}
      <Button
        variant={screen === item.id ? "default" : "ghost"}
        size="sm"
        onclick={() => navigate(item.id)}
      >
        {item.label}
      </Button>
    {/each}
  </header>

  <main class="flex-1">
    {#if screen === "assign"}
      <AssignTopic />
    {:else if screen === "topics"}
      <Topics />
    {:else if screen === "topic"}
      <Topic />
    {:else if screen === "chunks"}
      <Chunks />
    {:else if screen === "settings"}
      <Settings />
    {:else}
      <History />
    {/if}
  </main>
</div>