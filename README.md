# Homer

Simple app I made for [Speechify Homer](https://speechify.ai/blog/homer). For some reason, their desktop app for it is paywalled, even though their website says it is free, and it actually is free on iOS, and the API gives you free credits. So this just uses their API. Beats me why they won't just let you use the app for free, but until they fix that you can use this.

## Why Speechify Homer

- **Clean text.** It removes fillers, formats lists and emails, and fixes false starts.
- **Very fast.** Once you stop talking, it's transcribed and inserted almost instantly.
- **Free to try.** You can sign up and use Homer for free, and get 11 hours per month.
- **Private.** Speechify says your audio recordings and transcrips are never stored.

## What it does

- Dictates into any app with a global shortcut (Right Option/Alt by default).
- Lets you pick from three writing styles: formal, casual, or very casual.
- Uses a dictionary and phrase mappings to get technical vocabulary right.
- Keeps a local history of your dictations you can copy, select, and delete.
- Lives in the menu bar. A small overlay shows the audio level while you speak.
- Press Escape to cancel a dictation. Escape does not exit full-screen video.

## Requirements

- macOS 11+ or Windows 10+.
- A Speechify API key. Create one at https://platform.speechify.ai/ and enter it during setup.
- On macOS: Microphone and Accessibility permissions. The setup screens help you grant both. The app is not notarized, so macOS may block it the first time. Go to System Settings -> Privacy and Security -> Security and click Open Anyway.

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
