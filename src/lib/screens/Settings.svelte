<script lang="ts">
  import { onMount } from "svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import { getSettings, setChunkLimitMinutes } from "$lib/api.js";
  import { useApp } from "$lib/app-context.svelte.js";

  const app = useApp();

  let minutes = $state(29);
  let saved = $state(29);
  let error = $state<string | null>(null);
  let ok = $state(false);

  onMount(async () => {
    const s = await getSettings();
    minutes = s.chunkLimitMinutes;
    saved = s.chunkLimitMinutes;
  });

  $effect(() => {
    void app.refreshKey;
    void (async () => {
      const s = await getSettings();
      minutes = s.chunkLimitMinutes;
      saved = s.chunkLimitMinutes;
    })();
  });

  async function save() {
    error = null;
    ok = false;
    const rounded = Math.round(minutes);
    if (rounded < 1 || !Number.isFinite(rounded)) {
      error = "Enter a whole number of minutes (at least 1).";
      return;
    }
    try {
      await setChunkLimitMinutes(rounded);
      minutes = rounded;
      saved = rounded;
      ok = true;
      app.bumpRefresh();
    } catch (e) {
      error = e instanceof Error ? e.message : "Could not save";
    }
  }
</script>

<section class="flex max-w-md flex-col gap-6 p-6">
  <div>
    <h1 class="text-2xl font-semibold tracking-tight">Settings</h1>
    <p class="text-muted-foreground text-sm">
      Maximum chunk length in whole minutes. Default is 29. Silence between notes counts toward the limit.
    </p>
  </div>

  <div>
    <label class="text-sm font-medium" for="chunk-minutes">Chunk length (minutes)</label>
    <input
      id="chunk-minutes"
      type="number"
      min="1"
      step="1"
      class="border-input bg-background mt-1 w-full rounded-md border px-3 py-2 text-sm"
      bind:value={minutes}
    />
  </div>

  {#if error}
    <p class="text-sm text-red-600" role="alert">{error}</p>
  {/if}
  {#if ok}
    <p class="text-sm text-green-700" role="status">Saved.</p>
  {/if}

  <Button onclick={save} disabled={Math.round(minutes) === saved}>Save</Button>
</section>