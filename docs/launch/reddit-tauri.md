# r/tauri

<!--
Numbers and where they come from:
- Sub20's own process 7 MB, WebView2 214 MB idle, launch to a usable window 0.70 to 1.27 s (three runs): docs/plans/record.md "Performance (P1-T2)" (release test copy, Windows 11, 8 December 2026).
- With no window the process is 8 to 9 MB, with no WebView2 processes: CLAUDE.md "Shell decisions" (the tray); record.md "In the tray with a watch on" (22 November 2026).
- Everything else is a decision recorded in CLAUDE.md "Shell decisions": the loopback media server, the window built on a thread of its own, single-instance and the 150 ms batch, the NSIS hooks for "Open with", the updater and its relaunch arguments, FFmpeg as sidecars.
-->

**Status:** draft, not posted. **When:** Tuesday 2 February 2027, or r/rust that day: one of the two.

## Rules

**Not read for this draft.** Reddit refused automated access, so nobody here could read r/tauri's rules. Read them the week you post, quote the part on self-promotion here, and note the date.

> `[[RULES: the sentence(s) on self-promotion, quoted, from https://www.reddit.com/r/tauri/about/rules, read on DATE]]`

If the rules don't allow this post, don't post it.

## Title

```
What a real Tauri 2 app ran into: tray, "Open with", Linux video, updates (Sub20)
```

## Body

```
Sub20 is a desktop app that trims a video and compresses it under a size limit, mostly for Discord's upload limit. A Rust engine drives FFmpeg, the window is Svelte 5, and the shell is Tauri 2. MIT, Windows and Linux. Sub20's automated tests pass on Linux, but nobody has tried the installed app on a Linux desktop yet. Here are the places where Tauri needed me to think:

- Building a window from an event handler can deadlock WebView2. The window isn't made from the config at startup (`create: false`); `setup` builds it with a function that runs on a thread of its own, the same function the tray's click uses to bring it back. On Windows, closing the window destroys it and keeps the process in the tray, so with a folder watch running the process is 8 to 9 MB, with no WebView2 processes.
- WebKitGTK hands media to GStreamer, which can't read the asset protocol, so on Linux the preview is meant to play through a small loopback HTTP server: 127.0.0.1, a random port and token, registered files only, range requests. Windows uses the asset protocol.
- Explorer starts the app once per selected file, so "Open with" on 20 videos launches 20 processes. `tauri-plugin-single-instance` (registered first) catches the later ones, and the first collects what arrives until none comes for 150 ms and sends it as one batch in Explorer's order. For the Windows file associations I used NSIS hooks that add a verb under `SystemFileAssociations` and never the default program, because Tauri's own `fileAssociations` takes over `.mp4`'s default.
- The updater relaunches the new version with the old version's startup arguments. A copy started at sign-in carries `--tray`, so the new one would inherit it. The updater's before-exit hook writes a small file that says how the old one was running, and the new version reads and deletes it at start.
- The app ships two ways, with FFmpeg and without. FFmpeg is an `externalBin` sidecar called `sub20-ffmpeg`, not `ffmpeg`, because a Linux package puts sidecars in `/usr/bin`, where it would clash with the distribution's own package. Each kind updates to its own kind.
- A debug test copy only shows notifications from a folder ending in `\target\debug`; elsewhere the notification plugin sends them under the identifier, which only the installer registers, and Windows drops them silently.

Numbers, release build, Windows 11: the app's own process is 7 MB, WebView2 is about 214 MB when idle, and a window is usable in 0.70 to 1.27 s.

Code: https://github.com/Y4dd/Sub20 (CLAUDE.md has the shell decisions in full).
```
