# Phase 8: Found before 1.0

**Status:** see `PLAN.md`. **T1 and T2 started 2026-12-22 (owner); T3 and T4 are proposed.** **Runs before Phase 4's release (P4-T7)**, out of number order. **Depends on:** none. **Read first:** `CLAUDE.md`, [`../critique/before-1.0.md`](../critique/before-1.0.md)

## Goal
The two faults the December critique reproduced are fixed before 1.0, and the guidance the agents work from is true. Serves priorities 1 and 2.

## In scope
The four tasks below. T1 and T2 are for 1.0. T3 is for 1.0 only if its check fails in time. T4 holds nothing.

## Out of scope
New features (Phase 7, and Y4dd/Sub20#9 until the owner decides on it). Lite beyond T1's half (Phase 5).

---

## Tasks

**Order:**
- **T1 and T2 together:** T1 changes `command.rs` and `mix.ts`, T2 `engine.rs`. Both add tests to `crates/core/tests/e2e.rs`, so whichever lands second rebases.
- **T3** after its check. **T4** last, since it moves the text the others read.
- **After 0.9.7:** nobody has run these fixes outside this machine and CI. They aim for a 0.9.8 before 10 January.
- **Check budget:** about 3 of 30 minutes (T3).

### P8-T1: Mixed sound tracks keep their time
**Depends on:** none. **Model:** Opus.

**Reproduced** (2026-12-22, default settings): with two sound tracks, a second one that starts 3 s in comes out 3 s early, and so does what follows a 3 s hole in it. The app and Lite both do it. In Lite the other tracks also stop when the first one ends. One track alone is right.

**Build:**
- **App** (`command::audio_input`): `aresample=async=1:first_pts=0` before each track's `aformat`. Tried in plain FFmpeg: right on both clips, whole and trimmed. Check that ordinary clips come out as before, and that the CI's FFmpeg takes it too.
- **Lite** (`web/mix.ts`): pad a track with silence up to its first sample and across a hole, by the samples' own timestamps, and keep mixing after the first track ends, to the end of the kept part. The first track itself may start late or have a hole. Mediabunny calls `process` only for samples of the first track, so see what it allows there before choosing how.

**Test clips:** FFmpeg makes them. `-itsoffset 3` before the second track gives the late start, `-bsf:a:1 "noise=drop='between(pts*tb,3,6)'"` on a copy into MKV gives the hole, and a 4 s first track the early end. A one-second beep on the second track, found with `silencedetect`, says where it landed.

**Acceptance.** Automated: an e2e encode of the first two clips, whole and trimmed, with the beep within 0.1 s of its place; Lite's half through a unit seam in `mix.test.ts` for all three (P5-T2 adds the real encode). Manual: none.

### P8-T2: A picture that stops under its sound counts as short
**Depends on:** none. **Model:** Opus.

**Reproduced** (2026-12-22): a 12 s MP4 whose video data is zeroed from 5 s on gives 5 s of picture under 12 s of sound, reported as done. Read in `engine.rs`: with Replace, or the watch's "Delete them", the original then goes to the bin. From the backlog (P6-T5's `shortcut:` comment in `Engine::run`).

**Build:**
- Compare the picture's length in the result with the picture's in the kept part of the source, track by track, and treat a clear miss as P6-T5's `short_of` does: saved, the original kept, and said.
- **A source whose own picture is shorter than its sound** is healthy: compare with the source's picture, not with the plan.
- **The other way round,** from P6-T5's notes: a healthy clip whose stated length is that of a track left out (muted sound, subtitles) is called short today. Comparing by track should end that.
- `clearly_short`'s allowances stay as measured. FFprobe on the result costs a moment, so ask it only when something raises the doubt, or measure what asking every time costs.
- The words may need a second form: the result doesn't end early, its picture stops.

**Acceptance.** Automated: e2e encodes of the zeroed clip (Replace through the fake bin: the original stays), of a healthy clip whose picture is shorter than its sound (no warning, and Replace works), and of a muted clip whose sound ran on (no warning). Manual: none.

### P8-T3: "Smallest (AV1)" saves a file Discord plays
**Depends on:** none. **Model:** Opus. **Waits for** `docs/manual-tests/P8-T3.md`, one paste into Discord.

**Read, not confirmed:** the shipped profile "Smallest (AV1)" saves MKV with Opus (`settings.rs`, `Settings::default`), and nothing found says Discord plays MKV in the chat. From the backlog.

**If the MKV plays,** close this with the result, and add it to `CLAUDE.md`'s "Discord facts".

**If it doesn't, build:**
- The profile makes MP4 with AAC, in `settings.rs` and `mock.ts`.
- A saved copy of the old profile moves over only if nobody changed it, in `tidy()`, the way old default sizes do. A changed one stays.
- Options says beside MKV that Discord doesn't play it in the chat.

**Acceptance.** Automated: unit tests for the move (untouched, changed, renamed), a window spec for the note. Manual: the paste above.

### P8-T4: CLAUDE.md is true, and split by folder
**Depends on:** P8-T1, P8-T2. **Model:** Sonnet.

`CLAUDE.md` is 88 KB, loaded whole by every session. About 63 KB of it is decisions that matter to one folder.

**Build:**
- **Move, don't rewrite:** Engine decisions to `crates/core/CLAUDE.md`, Shell decisions to `src-tauri/CLAUDE.md`, Site decisions to `site/CLAUDE.md`, Interface decisions to `src/CLAUDE.md`, Lite decisions to `src/lib/web/CLAUDE.md`. Claude Code reads a folder's `CLAUDE.md` when it works on files there. Check that in one session before relying on it.
- **The root file** keeps the config, the hard rules, how work runs, the layers and the commands, with one line naming each moved section and its file.
- **Fix what points at the sections:** the skills, the reviewer, `PLAN.md`, `DESIGN.md`, `docs/`, and code comments that name a section.
- **Correct what is wrong** (the critique's finding 9): the canonical link and `robots.txt`, signing for 1.0, the site's checks, `github_events` as it then stands, and "Planned next".

**Acceptance.** Automated: `check`; a script run once that shows every line of the old file is in one of the new ones, apart from the corrections; the root file under 30 KB. Manual: none.

---

## Open questions
In `PLAN.md`.
