# r/rust

<!--
Numbers and where they come from (owner's machine: Windows 11, RTX 5070 Ti laptop GPU):
- h264_nvenc over the target on 5 of 26 first tries; hevc_nvenc 20 of 26; av1_nvenc 19 of 26: docs/plans/record.md "First tries per encoder" (8 December 2026).
- After the 7% aim: hevc_nvenc 3 of 26, av1_nvenc 4 of 26: record.md "A first aim per encoder..." (9 December 2026).
- The queue-order bug, the launcher kill, the locked partial file (error 32, retried for about five seconds), the 36,000-case planner comparison (counted 2026-12-23), the MIT / GPL 3 split: crates/core/CLAUDE.md, src-tauri/CLAUDE.md, src/CLAUDE.md, and "Hard rules" in the root CLAUDE.md.
- Sub20's own process 7 MB; WebView2 214 MB idle: record.md "Performance (P1-T2)" (8 December 2026).
-->

**Status:** draft, not posted. **When:** Tuesday 2 February 2027, or r/tauri that day: one of the two.

## Rules

**Not read for this draft.** Reddit refused automated access, so nobody here could read r/rust's rules. Read them the week you post, quote the part on self-promotion here, and note the date.

> `[[RULES: the sentence(s) on self-promotion, quoted, from https://www.reddit.com/r/rust/about/rules, read on DATE]]`

If the rules don't allow this post, don't post it. Follow the subreddit's own flair or thread rules over anything below.

## Title

```
Sub20: a Rust engine that drives FFmpeg to land a video under a size limit
```

## Body

```
I made a desktop app that trims a video and compresses it under a size, mostly so I could stop re-encoding game clips by hand to fit Discord's 20 MB upload limit. The engine is Rust, driving FFmpeg as a child process; the window is Tauri 2 with Svelte 5. MIT licensed, Windows and Linux. Sub20's automated tests pass on Linux, but nobody has tried the installed app on a Linux desktop yet. I'm posting here because of how the engine is put together.

A few things that shaped it:

- The engine crate has no GUI code. It talks to the outside through one trait, `EventSink`, and everything that runs FFmpeg sits behind a default `engine` feature, so the planner (pure functions from a probed video and some options to a bitrate and a size) builds on its own. The window calls the planner on every handle drag to show what the result will look like.
- The core is tested through real FFmpeg encodes, generated clips and an injected fake bin, not only unit tests. Tests that depend on queue order set the parallelism to 1; the ones that check a particular encoder name it.
- A real bug: a job takes its place in the queue synchronously in `Engine::start`, before its task is spawned. Spawn order is not run order on a multi-thread tokio runtime, and that was a real bug.
- Stopping FFmpeg on Windows: `ffmpeg.exe` can be a launcher (Chocolatey's shim starts the real FFmpeg as a child), and killing the launcher leaves FFmpeg running and writing. `taskkill /T /F` on the launcher's PID stops both. I found that on CI, where Chocolatey installs FFmpeg.
- Windows also keeps a killed FFmpeg's output file locked for a moment (error 32), so the cleanup guard that removes partial files retries for up to about five seconds. A CI runner's Defender held one for over a second.
- The size is strict: nothing over the target is ever saved. Every result is measured, and one that lands over is encoded again at a lower bitrate. On my RTX 5070 Ti, NVENC's HEVC and AV1 came out over the target on 20 and 19 of 26 first tries, so they now aim 7% under (3 and 4 of 26 over after).
- The window's mock backend has its own copy of the planner for design work without a Rust build, so a spec compares it with the Rust planner over 36,000 cases to keep the two from drifting apart.

Not verified: only NVIDIA's encoder has run on a real machine. Quick Sync, AMF and VAAPI use the usual FFmpeg flags and fall back to the CPU if they fail. Sub20's own process is 7 MB; the webview is the heavy part.

Code: https://github.com/Y4dd/Sub20
The engine's decisions are written down in crates/core/CLAUDE.md in the repository. I'd like to hear where the Rust could be better.
```

