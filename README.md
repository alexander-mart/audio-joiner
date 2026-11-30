# Audio Joiner

Local desktop and Android app for merging dictaphone voice memos into speech-sized chunks (~30 minutes by default). Audio stays on your device; nothing is uploaded.

Built with **Tauri 2**, **Svelte 5**, **Vite**, **TypeScript**, **Tailwind CSS 4**, and **shadcn-svelte** (minimal UI primitives). There is no PWA, no bundled ffmpeg, and no Node backend.

## Platforms (MVP)

- **Linux** — drag and drop MP3 or M4A/AAC files; uses system `ffmpeg` and `ffprobe` for decode/join/encode.
- **Android (arm64 and armeabi-v7a)** — appears in the recorder share sheet; accepts share intents for audio files. Redmi 7A needs the armeabi-v7a APK.

## Features (MVP)

- Group recordings into **topics**; assign files after share or drop.
- Order notes by time; drag between topics.
- **Chunks** — automatic layout up to the configured limit (default **29 minutes**), then build MP3 + Markdown manifest per chunk.
- **History** — past joins with frozen composition snapshots.
- **Settings** — chunk length in whole minutes.

Not in this release: 1.3× speed, Piper TTS dividers, transcription, accounts, sync, or Windows builds.

## Development

Requires Node.js, Rust, and (for Linux audio) system `ffmpeg`/`ffprobe`. Android builds need the Android SDK and `tauri android init` (Gradle under `src-tauri/gen/android`).

```bash
npm install
npm run tauri dev
```

Release Linux binary:

```bash
npm run tauri build
```

See [SPEC-mvp-v0.0.1.md](SPEC-mvp-v0.0.1.md) for the product specification (Russian).