# Homer

A small cross-platform dictation app. Press a shortcut, speak, and Homer writes clean text into the app you are using.

Homer uses [Speechify Homer](https://speechify.ai/blog/homer), Speechify's dictation model. Read the blog post to learn how the model works: https://speechify.ai/blog/homer

## Why Homer

- **Clean text.** It removes fillers, fixes false starts, and formats text without changing what you said.
- **Very fast.** You get finished text shortly after you stop speaking.
- **Free to try.** You can sign up and use Homer for free with generous free credits.
- **Private.** Audio and transcripts are not retained.

## What it does

- Dictates into any app with a global shortcut (Right Option/Alt by default).
- Turns speech into finished text: it removes fillers, fixes false starts, resolves self-corrections, and much more.
- Lets you pick a writing style: formal, casual, or very casual.
- Uses a dictionary and phrase mappings to get names and terms right.
- Sends cursor context and the dictionary to the model, so it can resolve names and terms, and fit text into existing sentences.
- Keeps a local history of your dictations.
- Lives in the menu bar. A small pill shows the audio level while you speak.
- Press Escape to cancel a dictation. Escape does not exit full-screen video.

## Requirements

- macOS 11+ or Windows 10+.
- A Speechify API key. Create one at https://platform.speechify.ai/ and enter it during setup.
- On macOS: Microphone and Accessibility permissions. The setup screens help you grant both. The app is not notarized, so macOS may block it the first time. Right-click the app and choose Open, then grant the permissions.

The API key is stored in a private file named `api_key` in the app's settings folder: `~/Library/Application Support/com.homer.desktop` on macOS and `%APPDATA%\com.homer.desktop` on Windows. Homer talks only to the Speechify dictation API.

## Run

```sh
npm install
npm run dev
```

## Build the app

```sh
npm run tauri build
```

On macOS, the app is written to `src-tauri/target/release/bundle/macos/Homer.app`.

## Project layout

- `src/` — React UI (setup, settings, history, and the dictation pill).
- `src-tauri/` — Tauri backend in Rust (dictation, hotkeys, permissions, tray, pill window).
- `scripts/` — icon and asset generation.
