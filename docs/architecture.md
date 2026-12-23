# Architecture

The map. The decisions behind each part live in `CLAUDE.md` (Layers) and in each folder's own `CLAUDE.md` (Engine, Shell, Lite, Site, Interface decisions); this file points there rather than restating them. Change it by proposing the change and logging it in `PLAN.md`.

## Stack

| Concern | Choice | Why | License |
|---|---|---|---|
| Engine | Rust, `crates/core` (`sub20-core`), FFmpeg as a child process | all behaviour in one tested crate; FFmpeg does the encoding | MIT (ours); FFmpeg GPL 3, built by `scripts/ffmpeg-build/` |
| Planner in the browser | `crates/plan-wasm`, `wasm32-unknown-unknown`, no bindgen | one planner for desktop, Lite and the size test | MIT (ours) |
| Desktop shell | Tauri 2 (`src-tauri`), plugins: updater, dialog, notification, single-instance, drag (CrabNebula) | native app, small, Windows and Linux | MIT / Apache-2.0 |
| Window | Svelte 5 (runes), TypeScript, Vite 8 | one window on three backends (`Backend` in `src/lib/types.ts`) | MIT |
| Lite media | WebCodecs, Mediabunny 1.62.1 | browser encode, read and write MP4 | MPL-2.0 (its package.json): accepted unmodified, notice preserved (PLAN.md, 2026-12-08) |
| Site | Astro 7, `@astrojs/sitemap`, the taste kit | static, GitHub Pages | MIT |
| Rust checks | rustfmt, clippy `-D warnings`, `cargo test`, `cargo deny check advisories` | in CI today | — |
| Window checks | svelte-check; browser driver `playwright-core` on the system browser (to add in P0-T4) | the mock backend as the simulated input | Apache-2.0 |
| Script tests | `node:test` (Node 24+) | no dependency | — |
| CI | GitHub Actions: `ci.yml`, `release.yml`, `ffmpeg.yml`, `pages.yml` | — | — |

Versions are pinned by `Cargo.lock` and `package-lock.json`.

## Code layout

```
crates/core/     the engine: planning (pure, also built for wasm), jobs, FFmpeg, watch, settings. Pure modules: plan, job, probe::MediaInfo, settings, encoders, command
crates/plan-wasm the planner exported to the browser
src-tauri/       the shell: one command per Backend method, tray, notices, sign-in, media server (Linux)
src/             the window (Svelte); src/lib/{tauri,mock}.ts and src/lib/web/ are the three backends
site/            the website (its own npm project)
scripts/         release, FFmpeg, wasm and workflow scripts (status, task)
docs/            PLAN's phases, manual tests, decisions, the archived plans and record
```

## The simulated input

- **The window:** the mock backend (`src/lib/mock.ts`), opened by URL flags (`?clips`, `?watch=…`, `?noffmpeg`, `?frame=native`, `?lite`), driven by `playwright-core` specs against `npm run dev` (P0-T4).
- **The engine:** `EventSink` collects job events; e2e tests run real FFmpeg on generated clips (`crates/core/tests/e2e.rs`); the bin and other system effects are injected closures.
- **Lite's encoder:** an injected `encode` behind the retry loop in `attempts.ts`, which `fit.ts` drives (P0-T3).
- **Not simulated:** real Discord, GPUs other than NVENC, the tray, notices and sign-in on a real Windows session, picture quality.

## Core types

`JobSpec`, `EncodeOptions`, `Plan`, `JobEvent`, `MediaInfo`, `Settings` in `crates/core`, mirrored by hand in `src/lib/types.ts`.
