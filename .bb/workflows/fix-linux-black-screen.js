export const meta = {
  name: "fix-linux-black-screen",
  description: "Disable the WebKit DMA-BUF renderer on Linux and verify the window paints",
  phases: [
    { title: "Fix", detail: "Set WEBKIT_DISABLE_DMABUF_RENDERER before Tauri starts" },
    { title: "Verify", detail: "Release build and a screenshot on this X11 session" },
  ],
};

const rules =
  "Workspace is /home/person/p/audio-joiner. Read docs/PLAN-linux-black-screen.md and follow it. " +
  "Do not commit, push, or edit the plan or this workflow. Do not change the frontend, Cargo.toml, Android, or add logs, a desktop wrapper, or WEBKIT_DISABLE_COMPOSITING_MODE. " +
  "Do not run sudo or dpkg.";

phase("Fix");
log("Fix on composer-2.5");
const fix = await agent(
  rules +
    " Edit only src-tauri/src/main.rs. Before audio_joiner_lib::run(), on target_os linux only, if WEBKIT_DISABLE_DMABUF_RENDERER is unset, set it to 1. Leave a value that is already set unchanged. Keep the Windows subsystem attribute. Add a short comment that WebKit 2.50 DMA-BUF leaves a black window on X11 with nouveau. Return the resulting main.rs and nothing else.",
  {
    provider: "acp-cursor",
    model: "composer-2.5",
    reasoningLevel: "medium",
    phase: "Fix",
    label: "webkit-dmabuf",
    schema: {
      type: "object",
      required: ["summary", "files"],
      additionalProperties: false,
      properties: {
        summary: { type: "string" },
        files: { type: "array", items: { type: "string" } },
      },
    },
  },
);

phase("Verify");
log("Verify on composer-2.5");
const verify = await agent(
  rules +
    " The previous agent reported: " +
    JSON.stringify(fix) +
    ". Confirm src-tauri/src/main.rs sets WEBKIT_DISABLE_DMABUF_RENDERER only when unset, and only on Linux, before run(). " +
    "Then build: npm run build in the repo root, then cargo build --release in src-tauri. " +
    "DISPLAY is :0.0. Quit any audio-joiner you started. Run src-tauri/target/release/audio-joiner with no WebKit env vars. " +
    "Screenshot the child window whose title is Audio Joiner and whose size is 900x700 (xwininfo -root -tree, then xwd). " +
    "Save the PNG at /tmp/aj-black-screen-verify.png. " +
    "A solid black frame is a failure. Success is a frame that shows the Topics screen. " +
    "Kill the process when the screenshot is saved. Do not install the deb.",
  {
    provider: "acp-cursor",
    model: "composer-2.5",
    reasoningLevel: "medium",
    phase: "Verify",
    label: "screenshot-release",
    schema: {
      type: "object",
      required: ["ok", "summary", "screenshot"],
      additionalProperties: false,
      properties: {
        ok: { type: "boolean" },
        summary: { type: "string" },
        screenshot: { type: "string" },
      },
    },
  },
);

return { fix: fix, verify: verify };
