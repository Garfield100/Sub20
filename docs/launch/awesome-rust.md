# Pull request to awesome-rust

<!--
Numbers and where they come from: none. The entry is the README's own description. The list's bar (stars or downloads) is read from its CONTRIBUTING.md on 2026-12-09; the repository's own numbers are `[[METRIC]]`, to be read from GitHub on the day.
-->

**Status:** draft, not posted. **When:** parked (owner, 2026-12-21) until **the repository meets the list's bar** (50 stars). Don't post it otherwise: the list says what it takes and the maintainers apply it.

## Rules

Read on 2026-12-09 from `https://github.com/rust-unofficial/awesome-rust/blob/main/CONTRIBUTING.md`:

- Accepted entries need at least 50 GitHub stars or 2000 downloads on crates.io (the TL;DR writes it as `stars > 50 | downloads > 2000`), "or an equivalent level of other popularity metrics (which should be specified in the PR)". Sub20 isn't on crates.io, so its metric would be the stars, or the downloads of its GitHub releases. `[[METRIC]]`: write the real number and where it is read from (GitHub's page, or the release assets' download counts), on the day.
- The template is `[ACCOUNT/REPO](https://github.com/ACCOUNT/REPO) [[CRATE](https://crates.io/crates/CRATE)] - DESCRIPTION`. Without a crate, leave the crate part out.
- A CI build badge goes after the description, separated by a space, with the branch in the image.
- Alphabetical order.

Read the file again the day you post.

## The entry

Under **Applications → Video** (on 2026-12-09 that heading exists in the list's Applications part, and again under Libraries; use the Applications one). Place it alphabetically among its neighbours: `[[ORDER: read the list that day and put the line where Y4dd/Sub20 sorts]]`.

```
* [Y4dd/Sub20](https://github.com/Y4dd/Sub20) - Desktop app that trims a video and compresses it under a file size limit, driving FFmpeg, with a Tauri window. [![CI](https://github.com/Y4dd/Sub20/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Y4dd/Sub20/actions/workflows/ci.yml)
```

Check against the neighbouring lines that day: the list's entries began with `*` on 2026-12-09, and whether the badge is the style they use.

## The pull request

Title: `Add Y4dd/Sub20`. Body:

```
Sub20 is a desktop app: a Rust engine that drives FFmpeg, in a Tauri 2 window, MIT licensed. It meets the list's bar by [[METRIC]].
```
