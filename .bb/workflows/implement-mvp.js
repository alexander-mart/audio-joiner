export const meta = {
  name: "implement-mvp",
  description: "Implement the audio-joiner MVP with Cursor subagents",
  phases: [
    { title: "Scaffold", detail: "Tauri and Svelte skeleton, files only" },
    { title: "Implement", detail: "Five disjoint modules" },
    { title: "Integrate", detail: "Wire the app and build on the cloud PC" },
    { title: "Audit", detail: "Read-only Grok 4.7 spec check" },
  ],
};

const writer = {
  provider: "acp-cursor",
  model: "composer-2.5",
  reasoningLevel: "medium",
};

const pieceSchema = {
  type: "object",
  required: ["summary", "files"],
  properties: {
    summary: { type: "string" },
    files: { type: "array", items: { type: "string" } },
    deps: { type: "array", items: { type: "string" } },
    notes: { type: "string" },
  },
};

const rules =
  "Workspace is /home/person/p/audio-joiner on machine pc. " +
  "Read SPEC-mvp-v0.0.1.md and docs/PLAN-mvp-workflow.md before editing. " +
  "The SPEC is Russian. User-facing UI copy is English. " +
  "Do not create docs/SPEC.md. Do not implement phase 2: no 1.3x speed, no Piper TTS, no transcription, no accounts, no sync, no Windows, no PWA. " +
  "Do not commit or push. Do not run npm, pnpm, cargo, rustc, ffmpeg, or tauri on this machine. Write source files only. " +
  "Use only the Cursor provider. Do not call Pi or any Timeweb model. " +
  "A human may stop this run to review, so leave the tree consistent.";

phase("Scaffold");
log("Scaffold on composer-2.5");
const scaffold = await agent(
  rules +
    " You are the scaffold agent. Create a Tauri 2 app with Svelte 5, Vite, and TypeScript, Tailwind 4, and only the shadcn-svelte sources the screens need. No SvelteKit, React, Node server, or bundled ffmpeg. " +
    "Create these stubs so later agents own disjoint files: src-tauri/src/lib.rs declaring mod plan, db, audio, commands; stub files plan.rs, db.rs, audio.rs, commands.rs; src/lib/screens/AssignTopic.svelte, Topics.svelte, Topic.svelte, Chunks.svelte, Settings.svelte, History.svelte; src/App.svelte that switches those screens. " +
    "Add a Tauri Android target skeleton only as far as Tauri 2 requires for arm64, and no extra plugins. " +
    "Rewrite README so it describes this local app, not a PWA. " +
    "Return a short summary of what you created.",
  Object.assign({}, writer, { phase: "Scaffold", label: "scaffold" }),
);

phase("Implement");
log("Five implementation agents");

const slices = [
  {
    label: "chunk-planner",
    own: "Only src-tauri/src/plan.rs and src-tauri/tests/plan.rs. Do not edit lib.rs or Cargo.toml.",
    task:
      "Implement the chunk planner and Rust tests. Default limit 29 minutes. About 0.4s of silence between notes counts toward the limit. Short notes fill the open chunk until the next one does not fit. A note longer than the limit closes the open chunk, then splits on the exact limit with no pause search. Each full piece is its own closed chunk labeled like 2/3. The remainder stays open for later short notes. A full piece is never mixed into another note's chunk. Order follows the topic note order.",
  },
  {
    label: "sqlite",
    own: "Only src-tauri/src/db.rs and files under src-tauri/src/db/. Do not edit lib.rs or Cargo.toml. List any crate dependency in deps.",
    task:
      "Implement SQLite in the app data dir for Topic, Note, and Join. A topic has id, name, created time; empty names are not saved. A note has id, topic, title, recordedAt as ISO-8601 with offset, duration, original filename, content hash, copy path, and order. A join stores when it was built, topic, order, a snapshot of each part (noteId, title, recordedAt, piece index when a long note was split), output MP3 path, and the markdown manifest. Re-import of the same hash does not create a second note. Files shared before a topic is chosen stay in an inbox.",
  },
  {
    label: "linux-audio",
    own: "Only src-tauri/src/audio.rs and files under src-tauri/src/audio/. Do not edit lib.rs or Cargo.toml.",
    task:
      "Implement the Linux encode path that calls system ffmpeg and ffprobe, not a bundled ffmpeg. Decode to PCM, insert about 0.4s silence between notes, encode speech MP3 mono 64 kbps, and write the markdown manifest. Do not byte-concatenate MP3. Original speed only. Dates in the manifest are ISO. If both day and time were parsed, use a full offset timestamp; if only a day, use YYYY-MM-DD. Parse MIUI filenames (yyyyMMdd_HHmmss and close variants), else ID3, else mtime. Timezone is the device local zone.",
  },
  {
    label: "screens",
    own: "Only files under src/. You may fill the screen stubs and the screen switch in App.svelte. Do not edit src-tauri or package manager config.",
    task:
      "Build the English screens: Assign topic (pick or create a topic after share or drop), Topics (list plus add), Topic (title, duration, drag onto another topic), Chunks (proposed layout, drag to reorder, sum versus the limit, build), Settings (chunk length in whole minutes, default 29), History (past joins and their snapshots). Drag and drop is plain HTML, no DnD library. A chunk over the limit cannot be built until the layout fits. Deleting a note and deleting a join are separate and never delete the original file.",
  },
  {
    label: "android-share",
    own: "Only the Android target under src-tauri (gen/android, mobile manifests, and src-tauri/src/android if you create it). Do not edit lib.rs, Cargo.toml, or src/.",
    task:
      "Accept ACTION_SEND and ACTION_SEND_MULTIPLE for audio/*. Also accept application/octet-stream when the extension or header is MP3 or M4A/AAC. Reject anything else with a clear error. Copy into the app directory and leave the source file alone. Several files from one share go to one chosen topic. Decode with MediaExtractor and MediaCodec. Encode MP3 with a narrow libmp3lame, not full libavcodec. arm64 release only. Do not download an SDK and do not build an APK.",
  },
];

const parts = await parallel(
  slices.map(function (slice) {
    return function () {
      return agent(
        rules +
          " You are one implementation agent. " +
          slice.own +
          " " +
          slice.task +
          " Call bb_workflow_result exactly once with the summary, the files you wrote, any dependency names someone else must add, and notes.",
        Object.assign({}, writer, {
          phase: "Implement",
          label: slice.label,
          schema: pieceSchema,
        }),
      );
    };
  }),
);

const done = parts.filter(Boolean);
log(
  "Implement finished: " +
    done.length +
    " of " +
    slices.length +
    ". Dropped " +
    (slices.length - done.length) +
    ".",
);

phase("Integrate");
log("Integrate and cloud build");
const integrated = await agent(
  rules +
    " You are the integrate agent. Scaffold summary: " +
    JSON.stringify(scaffold) +
    " Module results (null means that agent failed): " +
    JSON.stringify(parts) +
    " Wire Tauri commands in src-tauri/src/lib.rs, commands.rs, and Cargo.toml. You are the only agent who may edit those shared files. " +
    "Do not compile on pc. Heavy commands run on the connected cloud PC host_tpn2tieq5h, hostname 20dd16fd6868, via `bb terminal run --machine host_tpn2tieq5h`. " +
    "That machine has git and Node, and does not yet have Rust, ffmpeg, or this repo. About 4 GB of 30 GB is free. Copy the working tree there without a general git push, install rustup and ffmpeg, then run cargo test and the frontend build. Do not install the Android SDK. If the disk fills, stop and report that. Do not move the build back onto pc. " +
    "If the Linux binary builds, publish that binary as a GitHub Release on alexander-mart/audio-joiner and put the download URL in releaseUrl. Push only what that release needs. Do not publish an APK. If the binary or the release fails, set releaseUrl to an empty string and explain why in summary. " +
    "Call bb_workflow_result once.",
  Object.assign({}, writer, {
    phase: "Integrate",
    label: "integrate",
    schema: {
      type: "object",
      required: ["summary", "tests", "releaseUrl"],
      properties: {
        summary: { type: "string" },
        tests: { type: "string" },
        releaseUrl: { type: "string" },
      },
    },
  }),
);

phase("Audit");
log("Spec audit inherits Cursor grok-4.7");
const audit = await agent(
  "Read /home/person/p/audio-joiner/SPEC-mvp-v0.0.1.md and the code that was just written. " +
    "Integrate report: " +
    JSON.stringify(integrated) +
    " You are the read-only reviewer. This workflow leaves your model unset so you inherit the origin thread: Cursor Grok 4.7 medium. Stay on that model. Do not edit files, do not run package installs or compilers, and do not use Pi or Timeweb. " +
    "List gaps against the MVP spec. Phase 2 items are out of scope and are not gaps. Call bb_workflow_result once.",
  {
    phase: "Audit",
    label: "spec-audit",
    schema: {
      type: "object",
      required: ["gaps"],
      properties: {
        gaps: {
          type: "array",
          items: {
            type: "object",
            required: ["severity", "summary"],
            properties: {
              severity: { enum: ["blocker", "major", "minor"] },
              summary: { type: "string" },
              file: { type: "string" },
            },
          },
        },
      },
    },
  },
);

return { scaffold: scaffold, parts: parts, integrated: integrated, audit: audit };
