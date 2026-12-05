<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { Button } from "$lib/components/ui/button/index.js";
  import {
    assignInboxToTopic,
    createTopicAndAssign,
    importFiles,
    invokeErrorMessage,
    listInbox,
    listTopics,
    pickAudioFilesFromDevice,
    updateNote,
  } from "$lib/api.js";
  import { isAndroidWebView } from "$lib/platform.js";
  import { shareImportError } from "$lib/share-status.svelte.js";
  import { formatDuration } from "$lib/format.js";
  import { useApp } from "$lib/app-context.svelte.js";
  import type { InboxItem, Topic } from "$lib/types.js";

  const app = useApp();

  let inbox = $state<InboxItem[]>([]);
  let topics = $state<Topic[]>([]);
  let newTopicName = $state("");
  let selectedTopicId = $state<string | null>(null);
  let busy = $state(false);
  let picking = $state(false);
  let error = $state<string | null>(null);
  const android = isAndroidWebView();

  /** Per-row draft values keyed by inbox id */
  let titleDrafts = $state<Record<string, string>>({});
  let recordedAtDrafts = $state<Record<string, string>>({});

  function syncDrafts(items: InboxItem[]) {
    titleDrafts = Object.fromEntries(items.map((i) => [i.id, i.title]));
    recordedAtDrafts = Object.fromEntries(items.map((i) => [i.id, i.recordedAt]));
  }

  async function load() {
    [inbox, topics] = await Promise.all([listInbox(), listTopics()]);
    syncDrafts(inbox);
    if (topics.length > 0 && !selectedTopicId) selectedTopicId = topics[0].id;
  }

  onMount(() => {
    void load();

    let unlisten: (() => void) | undefined;
    void (async () => {
      unlisten = await getCurrentWebview().onDragDropEvent((event) => {
        if (event.payload.type !== "drop") return;
        const paths = event.payload.paths;
        if (!paths?.length) return;
        void (async () => {
          error = null;
          try {
            await importFiles(paths);
            await load();
          } catch (e) {
            error = invokeErrorMessage(e, "Could not import files");
          }
        })();
      });
    })();

    return () => {
      unlisten?.();
    };
  });

  $effect(() => {
    void app.refreshKey;
    void load();
  });

  async function confirmExisting() {
    if (!selectedTopicId || inbox.length === 0) return;
    busy = true;
    error = null;
    try {
      await assignInboxToTopic(
        inbox.map((i) => i.id),
        selectedTopicId,
      );
      app.bumpRefresh();
      app.navigate("topic", selectedTopicId);
    } catch (e) {
      error = invokeErrorMessage(e, "Could not assign files");
    } finally {
      busy = false;
    }
  }

  async function confirmNew() {
    const name = newTopicName.trim();
    if (!name || inbox.length === 0) return;
    busy = true;
    error = null;
    try {
      const topic = await createTopicAndAssign(
        inbox.map((i) => i.id),
        name,
      );
      newTopicName = "";
      app.bumpRefresh();
      app.navigate("topic", topic.id);
    } catch (e) {
      error = invokeErrorMessage(e, "Could not create topic");
    } finally {
      busy = false;
    }
  }

  function onDragOver(e: DragEvent) {
    e.preventDefault();
  }

  async function chooseFiles() {
    if (!android || picking || busy) return;
    picking = true;
    error = null;
    try {
      const paths = await pickAudioFilesFromDevice();
      if (paths.length > 0) {
        await importFiles(paths);
        await load();
      }
    } catch (e) {
      error = invokeErrorMessage(e, "Could not import files");
    } finally {
      picking = false;
    }
  }

  async function saveInboxTitle(itemId: string) {
    const t = (titleDrafts[itemId] ?? "").trim();
    const item = inbox.find((i) => i.id === itemId);
    if (!item || !t || t === item.title) {
      if (item) titleDrafts[itemId] = item.title;
      return;
    }
    error = null;
    try {
      const updated = await updateNote(itemId, { title: t });
      inbox = inbox.map((i) =>
        i.id === itemId ? { ...i, title: updated.title, recordedAt: updated.recordedAt } : i,
      );
      titleDrafts[itemId] = updated.title;
      recordedAtDrafts[itemId] = updated.recordedAt;
    } catch (e) {
      error = invokeErrorMessage(e, "Could not update title");
      titleDrafts[itemId] = item.title;
    }
  }

  async function saveInboxRecordedAt(itemId: string) {
    const v = (recordedAtDrafts[itemId] ?? "").trim();
    const item = inbox.find((i) => i.id === itemId);
    if (!item || v === item.recordedAt) return;
    error = null;
    try {
      const updated = await updateNote(itemId, { recordedAt: v });
      inbox = inbox.map((i) =>
        i.id === itemId ? { ...i, title: updated.title, recordedAt: updated.recordedAt } : i,
      );
      titleDrafts[itemId] = updated.title;
      recordedAtDrafts[itemId] = updated.recordedAt;
    } catch (e) {
      error = invokeErrorMessage(e, "Could not update recorded date");
      recordedAtDrafts[itemId] = item.recordedAt;
    }
  }

  function onFieldKeydown(e: KeyboardEvent) {
    if (e.key === "Enter") {
      e.preventDefault();
      (e.currentTarget as HTMLInputElement).blur();
    }
  }
</script>

<section class="flex max-w-2xl flex-col gap-6 p-6">
  <div>
    <h1 class="text-2xl font-semibold tracking-tight">Assign topic</h1>
    <p class="text-muted-foreground text-sm">
      Choose where incoming voice notes belong. Original files on your device are never deleted.
    </p>
  </div>

  {#if error || shareImportError()}
    <p class="text-sm text-red-600" role="alert">{error ?? shareImportError()}</p>
  {/if}

  {#if android}
    <div class="border-border flex flex-col items-center gap-3 rounded-lg border border-dashed p-6 text-center">
      <p class="text-sm">Choose MP3 or M4A from storage, or share from the recorder.</p>
      <Button variant="outline" disabled={picking || busy} onclick={chooseFiles}>
        {picking ? "Opening…" : "Choose files"}
      </Button>
    </div>
  {:else}
    <div
      class="border-border rounded-lg border border-dashed p-6 text-center"
      ondragover={onDragOver}
      role="region"
      aria-label="Drop audio files"
    >
      <p class="text-sm">Drop MP3 or M4A files here.</p>
    </div>
  {/if}

  {#if inbox.length === 0}
    <p class="text-muted-foreground text-sm">No files are waiting for a topic.</p>
  {:else}
    <div>
      <h2 class="text-sm font-semibold">Incoming ({inbox.length})</h2>
      <ul class="mt-2 flex flex-col gap-2" role="list">
        {#each inbox as item (item.id)}
          <li class="border-border flex flex-col gap-2 rounded-md border px-3 py-2 text-sm">
            <div class="flex justify-between gap-2">
              <input
                type="text"
                class="border-input bg-background min-w-0 flex-1 rounded-md border px-3 py-2 text-sm font-medium"
                bind:value={titleDrafts[item.id]}
                onblur={() => void saveInboxTitle(item.id)}
                onkeydown={onFieldKeydown}
                aria-label="Title for {item.originalFilename}"
              />
              <span class="text-muted-foreground shrink-0 tabular-nums">{formatDuration(item.durationSec)}</span>
            </div>
            <input
              type="text"
              class="border-input bg-background w-full rounded-md border px-3 py-2 text-sm"
              bind:value={recordedAtDrafts[item.id]}
              onblur={() => void saveInboxRecordedAt(item.id)}
              onkeydown={onFieldKeydown}
              aria-label="Recorded at for {item.originalFilename}"
            />
          </li>
        {/each}
      </ul>
    </div>

    <div class="flex flex-col gap-4">
      <div>
        <label class="text-sm font-medium" for="existing-topic">Existing topic</label>
        <select
          id="existing-topic"
          class="border-input bg-background mt-1 w-full rounded-md border px-3 py-2 text-sm"
          bind:value={selectedTopicId}
          disabled={topics.length === 0}
        >
          {#if topics.length === 0}
            <option value={null}>No topics yet</option>
          {:else}
            {#each topics as t (t.id)}
              <option value={t.id}>{t.name}</option>
            {/each}
          {/if}
        </select>
        <Button class="mt-2" disabled={busy || !selectedTopicId} onclick={confirmExisting}>
          Assign to selected topic
        </Button>
      </div>

      <div>
        <label class="text-sm font-medium" for="new-topic">New topic</label>
        <input
          id="new-topic"
          type="text"
          class="border-input bg-background mt-1 w-full rounded-md border px-3 py-2 text-sm"
          placeholder="Topic name"
          bind:value={newTopicName}
        />
        <Button class="mt-2" variant="outline" disabled={busy || !newTopicName.trim()} onclick={confirmNew}>
          Create topic and assign
        </Button>
      </div>
    </div>
  {/if}
</section>