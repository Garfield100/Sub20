# r/opensource

<!--
Numbers and where they come from:
- MIT licence; FFmpeg as GPL 3 binaries built by Sub20 with their sources and build scripts published beside them; SHA-256 checksums with each release: CLAUDE.md "Hard rules" and "Shell decisions"; docs/using-sub20.md "Updates and checksums".
- No telemetry; the update check is the only request the app makes by itself: CLAUDE.md "Hard rules".
- No other figures.
-->

**Status:** draft, not posted. **When:** parked (owner, 2026-12-21); not on the calendar.

## Rules

**Not read for this draft.** Reddit refused automated access, so nobody here could read r/opensource's rules. Read them the week you post, quote the part on self-promotion here, and note the date.

> `[[RULES: the sentence(s) on self-promotion, quoted, from https://www.reddit.com/r/opensource/about/rules, read on DATE]]`

If the rules don't allow this post, don't post it.

## Title

```
Sub20: an MIT-licensed desktop app that trims a video and fits it under a size limit
```

## Body

```
I wrote Sub20 because I was always re-encoding clips by hand to get them under Discord's upload limit. You drop videos in, trim each with two handles, pick a size, and every result comes out under it. It's a Rust engine driving FFmpeg in a Tauri window, for Windows and Linux.

The licensing, in short:

- Sub20 is MIT.
- It has no account, no ads and no telemetry. The update check is the only request the app makes by itself, and it can be switched off.
- FFmpeg does the encoding, and it is GPL 3. It ships as a separate program beside the app, built by the project from pinned source archives, with every source archive and the build scripts published next to the binaries in the release. You can also take the download without FFmpeg and use the one on your system.
- Each release has SHA-256 checksums.

What's missing: there is no macOS version. Sub20's automated tests pass on Linux, but nobody has tried the installed app on a Linux desktop yet. Only NVIDIA's encoder has been tried; if an encoder fails, the CPU takes over.

Issues and pull requests are welcome, and test results from Intel and AMD GPUs most of all.

https://github.com/Y4dd/Sub20
```
