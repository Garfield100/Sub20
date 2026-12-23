# Contributing to Sub20

Thanks for helping. Bug reports, test results from hardware we don't have,
and pull requests are all welcome.

## Reporting a bug

Open an issue with the bug form. The most useful things to include:

- The diagnostics: **Copy diagnostics** at the bottom of Settings, then
  paste. It
  holds the versions, your system, GPU and the encoders found, with your
  home folder written as `~`.
- What you did, what you expected, and what happened.
- The FFmpeg log for the job ("Show log" under the video).
- If you can share it, a short clip that shows the problem.

Results from Intel and AMD GPUs are especially welcome: the encoder
settings for those have not been tried on real hardware here yet.

Questions (how to do something, whether Sub20 can) go to
[Discussions](https://github.com/Y4dd/Sub20/discussions). Issues labelled
`good first issue` are small and self-contained; `help wanted` marks ones
that need hardware or know-how we don't have.

By contributing, you agree that your work is published under the
[MIT licence](LICENSE), like the rest of Sub20.

## What to expect

- **Answers.** For the first month after 1.0, every new issue gets
  an answer from the maintainer within two days. After
  that it is one person working in spare time, so it may take longer.
- **Easy places to start.** At least five issues labelled
  [`good first issue`](https://github.com/Y4dd/Sub20/labels/good%20first%20issue)
  are open at any time. Each says where to look and what done means. If
  you pick one, say so in a comment so two people don't do the same work.
  If two weeks pass without a pull request, it is open to others again;
  just say if you need longer.

## Building

You need [Rust](https://rustup.rs) 1.80 or newer, Node.js 24 or newer,
FFmpeg 6 or newer, and the
[Tauri prerequisites](https://tauri.app/start/prerequisites/) for your
system (WebView2 on Windows, WebKitGTK 4.1 on Linux).

```bash
npm install
npm run dev            # the interface in a browser, with invented clips
npm run tauri dev      # the real app, with live reload
npm run tauri build    # an installer for this system, in target/release/bundle/
cargo test --workspace # unit tests and real FFmpeg encodes
```

`npm run dev` serves `http://localhost:1420` with simulated encodes. Add
`?clips` to the address to start with the demo clips loaded, and
`?frame=native` to see the Linux window frame instead of the Windows one.

### Bundling FFmpeg

`npm run tauri build` makes Sub20 without FFmpeg, which finds FFmpeg on the
system. To build the one with FFmpeg inside, as the releases do:

```bash
node scripts/fetch-ffmpeg.mjs
npx tauri build --config src-tauri/tauri.bundled.conf.json
```

The script downloads the FFmpeg build pinned in `scripts/ffmpeg.json` for
this system, checks its SHA-256, and puts `sub20-ffmpeg` and
`sub20-ffprobe` in `src-tauri/binaries/`. The app prefers them over an
FFmpeg on `PATH`. Those builds are GPL; the licence and where the build came
from ship inside the app.

### Releases

The maintainer sets the version with `npm run set-version -- x.y.z` and
pushes a `v*` tag. `.github/workflows/release.yml` then builds both kinds
(Sub20, and Sub20 without FFmpeg) for Windows and Linux and puts them on a
draft release with the update feed (`latest.json`) and `SHA256SUMS.txt`.
Updates are signed with the `TAURI_SIGNING_PRIVATE_KEY` secret.

### The README's pictures

`node scripts/demo/readme.mts TEMP` makes them again from the window with
invented clips; only the download button is drawn by hand. It needs FFmpeg,
Edge (Windows) or Chrome, and `npm ci` in `site/`. TEMP is a folder for the
frames.

## How the code is laid out

Sub20 is a native desktop app: a Rust engine that drives FFmpeg, in a
[Tauri](https://tauri.app) window.

[`CLAUDE.md`](CLAUDE.md) holds the design notes: the layers, and what has
and has not been verified. Why each decision was made is in the `CLAUDE.md` of
its folder (it lists them): read the one for the part you are changing. The
short version:

- `crates/core` is the engine and holds all behaviour. Put logic there, with
  a test.
- `src-tauri` is a thin shell: one command for each `Backend` method.
- `src` is the window (Svelte 5). It talks to the app only through the
  `Backend` interface in `src/lib/types.ts`.

[`docs/architecture.md`](docs/architecture.md) is the map. In the engine
(`crates/core/src`), the files you are most likely to want:

| File | Does |
| --- | --- |
| `probe.rs` | reads a file's facts with ffprobe |
| `plan.rs` | size limit to bitrates, resolution and frame rate |
| `encoders.rs`, `hardware.rs` | the encoders Sub20 knows, and which work here |
| `command.rs` | builds the FFmpeg command line |
| `engine.rs` | the queue: run, report, cancel, fall back, retry |
| `cut.rs`, `output.rs` | cutting a result, naming and saving it |
| `watch.rs` | the folder watch |

The engine talks to the world through one trait, `EventSink`, so a
command-line tool or a server could use it as the window does.
`crates/core/tests/e2e.rs` runs real FFmpeg encodes (sizes, trims, retries,
cancel, fallback, the queue, the watch) and skips them when FFmpeg is not
installed.

## Before opening a pull request

```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm run check
```

CI runs the same checks on Windows and Linux.

- One change per pull request, with a message that says what changed and
  why.
- If an AI tool wrote a significant part of the change, say so in the
  pull request.
- For interface changes, attach screenshots in both the dark and light
  themes. `npm run dev` with `?clips` in the address opens the demo clips.
- Add a line to `CHANGELOG.md` under "Unreleased".
- Keep the interface's wording plain: sentence case, plain verbs, errors
  that name the cause and the fix.

## Conduct

Be kind and assume good intent. Everyone taking part follows the
[code of conduct](CODE_OF_CONDUCT.md), which also says how to report a
problem privately.
