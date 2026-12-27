# Phase 8: Found before 1.0

**Status:** see `PLAN.md`. **All done but T3, which waits on its Discord check.** **Runs before Phase 4's release (P4-T7)**, out of number order. **Depends on:** none. **Read first:** `CLAUDE.md`, [`../critique/before-1.0.md`](../critique/before-1.0.md)

## Goal
The two faults the December critique reproduced are fixed before 1.0, and the guidance the agents work from is true. Serves priorities 1 and 2.

## In scope
The six tasks below. T1, T2 and T5 are for 1.0, and T6 takes them to testers first. T3 is for 1.0 only if its check fails in time. T4 holds nothing.

## Out of scope
New features (Phase 7, and Y4dd/Sub20#9, which the owner answered: not before 1.0). Lite beyond T1's half (Phase 5).

---

## Tasks

**Order:**
- **T1 and T2 together:** T1 changes `command.rs` and `mix.ts`, T2 `engine.rs`. Both add tests to `crates/core/tests/e2e.rs`, so whichever lands second rebases.
- **T3** after its check. **T4** last, since it moves the text the others read.
- **After 0.9.7:** nobody has run these fixes outside this machine and CI. They aim for a 0.9.8 before 10 January.
- **Check budget:** about 3 of 30 minutes (T3).

### P8-T1: Mixed sound tracks keep their time [done 2026-12-22]
**Depends on:** none. **Model:** Opus.

**Reproduced** (2026-12-22, default settings): with two sound tracks, a second one that starts 3 s in comes out 3 s early, and so does what follows a 3 s hole in it. The app and Lite both do it. In Lite the other tracks also stop when the first one ends. One track alone is right.

**Build:**
- **App** (`command::audio_input`): `aresample=async=1:first_pts=0` before each track's `aformat`. Tried in plain FFmpeg: right on both clips, whole and trimmed. Check that ordinary clips come out as before, and that the CI's FFmpeg takes it too.
- **Lite** (`web/mix.ts`): pad a track with silence up to its first sample and across a hole, by the samples' own timestamps, and keep mixing after the first track ends, to the end of the kept part. The first track itself may start late or have a hole. Mediabunny calls `process` only for samples of the first track, so see what it allows there before choosing how.

**Test clips:** FFmpeg makes them. `-itsoffset 3` before the second track gives the late start, `-bsf:a:1 "noise=drop='between(pts*tb,3,6)'"` on a copy into MKV gives the hole, and a 4 s first track the early end. A one-second beep on the second track, found with `silencedetect`, says where it landed.

**Acceptance.** Automated: an e2e encode of the first two clips, whole and trimmed, with the beep within 0.1 s of its place; Lite's half through a unit seam in `mix.test.ts` for all three (P5-T2 adds the real encode). Manual: none.

**Built:** 2026-12-22.
- **App:** the filter as tried, on every mixed track (`command::audio_input`), so sound-only results get it too. An ordinary clip whose tracks start at 0 mixes to the same samples as before; trimmed, a 44.1 kHz track differs by a fraction of a sample. A track that really starts 2 ms late now does. FFmpeg's own rule leaves a sound within 0.1 s of its time alone. It makes a late start's silence in one piece, 1.6 GB for a track that starts an hour in (a `shortcut:` comment says so).
- **The samples' own timestamps don't show a hole in Lite,** so padding by them couldn't work. Chromium's decoder counts time from the first packet it is given: the samples of the test clip's second track ran on to 9.0 s without a gap, and its packets to 12.0 s. `mix.ts` follows the packets beside the decoder (`inTime`), and starts decoding again once holes add up to 0.1 s, one large or several small (the review's find: twenty of 60 ms came out over a second early). That also covers a hole in an MP4, where the packet before it is stated to last through it.
- **The mix no longer goes through `process`,** which is never told that the first track is over. Every track is decoded and mixed in `mix.ts`, and the mix goes into the file beside a `composable` conversion of the picture alone, a second at a time and in step with it, so neither piles up in memory. This changed `fit.ts`, which the brief didn't name. A clip with one track, or with mixing off, takes the path it had.
- **The picture and the mix share one start:** the trim's, else the file's first timestamp. An MPEG-TS clip begins at 1.4 s, and counted from 0 its extra tracks would now be that late. Trimmed, its sound was 0.4 s early before, and is right now.
- **5.1 is folded down in `mix.ts`,** because the first track no longer gets Mediabunny's. A 5.1 track that wasn't the first used to lose its centre and surrounds.
- **Measured** with the real `fit` in headless Edge, whole and trimmed by a second: a beep on the second track that starts late (MP4), with a hole (MKV and MP4), on a first track that does either, after a first track that ends at 4 s, with small holes that add up, and in ordinary MP4, MKV and TS clips. All landed within 0.05 s. Cancelling half-way or after the picture was finished, and a sound track that can't be decoded, left no file, encoder or decoder behind, and three minutes of 360p took as long as before (9 and 10 s, twice each).
- **Not fixed: one track alone with a hole, in Lite.** The app is right there; Lite plays what follows 3 s early, for the same decoder reason, through Mediabunny's own path. It was so before, and the critique's "one track alone keeps its time" holds for the app only.
- **Tests:** `mixed_tracks_keep_their_time` (e2e) fails without the filter. `mix.test.ts` decodes its made-up tracks the way Chromium does, holes hidden.

### P8-T2: A picture that stops under its sound counts as short [done 2026-12-22]
**Depends on:** none. **Model:** Opus.

**Reproduced** (2026-12-22): a 12 s MP4 whose video data is zeroed from 5 s on gives 5 s of picture under 12 s of sound, reported as done. Read in `engine.rs`: with Replace, or the watch's "Delete them", the original then goes to the bin. From the backlog (P6-T5's `shortcut:` comment in `Engine::run`).

**Build:**
- Compare the picture's length in the result with the picture's in the kept part of the source, track by track, and treat a clear miss as P6-T5's `short_of` does: saved, the original kept, and said.
- **A source whose own picture is shorter than its sound** is healthy: compare with the source's picture, not with the plan.
- **The other way round,** from P6-T5's notes: a healthy clip whose stated length is that of a track left out (muted sound, subtitles) is called short today. Comparing by track should end that.
- `clearly_short`'s allowances stay as measured. FFprobe on the result costs a moment, so ask it only when something raises the doubt, or measure what asking every time costs.
- The words may need a second form: the result doesn't end early, its picture stops.

**Acceptance.** Automated: e2e encodes of the zeroed clip (Replace through the fake bin: the original stays), of a healthy clip whose picture is shorter than its sound (no warning, and Replace works), and of a muted clip whose sound ran on (no warning). Manual: none.

**Built:** 2026-12-22. Made to fail first, with a fake bin: Replace and the watch's "Delete them" both binned the original of a clip whose picture died at 5 s of 12.
- **A result is measured by its packets, track by track,** every time. What it states isn't enough: FFprobe says an empty picture track in an MKV or fragmented MP4 is as long as the file, and an MP4 with B-frames can state its picture 7 s short. It costs about 0.1 s, 0.4 s at 450 MB (`record.md`, "Stated lengths"), and a doubt can't come from `out_time`, which follows the longest track.
- **The source settles a doubt.** A kept track that ends clearly before the plan sends FFprobe to the source around that point (`engine::gave_out`). The track is lost if the source goes on with it, or if the source stops there too without having stated so. It simply ends there if it runs as far as the source states, or if something else in the source starts near the end of the part kept. One long packet from before (a timecode, a subtitle) isn't enough: a recording that was cut off has those too.
- **No answer keeps the original,** from the source or from the result.
- **Sound that dies under its picture** was binned the same way, and the same check covers it.
- **What P6-T5 called short and wasn't** is settled too: muted sound that ran on, subtitles, "sound only" of a longer picture, a still picture that is held. The finished clip then shows its real length. Three rare ones are still called short, which only keeps the original: a muted `.ts` whose sound starts well before its picture, a silent MKV trimmed inside a hold that lasts over 10 s past the trim, and a `.wmv` trimmed after its picture is over (WMV states the file's length for every track).
- **The words:** `short_of` stays the one thing Replace, the watch and the notice ask. `JobResult::stopped` adds which track and where, for "The picture stops 7 s before the end" on the stage, "picture stops early" in History, and the notice. `?short=picture` and `?short=sound` show it on the mock.
- **The engine is given its bin** (`Engine::with_bin`), so no e2e test can reach the real one. `the_watch_keeps_an_original_that_gave_out` covers "Delete them".
- **A trim inside a held frame** comes out with no picture with FFmpeg 9.0, which Sub20 ships, so it is said and the original stays, half a second's trim included. FFmpeg 6.1 (Ubuntu's) repeats a frame until the next one instead, so there nothing is missing. A track that begins after the trim isn't missed either.
- **Not done:** only ends are compared. A gap at the start or in the middle isn't noticed, nor a picture that decodes to garbage, nor one of several mixed sound tracks that dies under the others, nor up to a second of one track where a file was cut off within a second of the end of the part kept (nothing readable is lost; it only isn't said). **Found, not fixed:** trimming a `.ts` file loses the picture up to its next keyframe (the first 2 s of a trim from 4 s, keyframes every 3 s), and all of it if none follows; only the second is said. A `.ts` with a still of over half a minute, trimmed inside it, showed 4 s of the picture from after it (seen in the review).

### P8-T3: "Smallest (AV1)" saves a file Discord plays
**Depends on:** none. **Model:** Opus. **Waits for** `docs/manual-tests/P8-T3.md`, one paste into Discord.

**Read, not confirmed:** the shipped profile "Smallest (AV1)" saves MKV with Opus (`settings.rs`, `Settings::default`), and nothing found says Discord plays MKV in the chat. From the backlog.

**If the MKV plays,** close this with the result, and add it to `CLAUDE.md`'s "Discord facts".

**If it doesn't, build:**
- The profile makes MP4 with AAC, in `settings.rs` and `mock.ts`.
- A saved copy of the old profile moves over only if nobody changed it, in `tidy()`, the way old default sizes do. A changed one stays.
- Options says beside MKV that Discord doesn't play it in the chat.

**Acceptance.** Automated: unit tests for the move (untouched, changed, renamed), a window spec for the note. Manual: the paste above.

### P8-T4: CLAUDE.md is true, and split by folder [done 2026-12-23]
**Depends on:** P8-T1, P8-T2. **Model:** Sonnet.

`CLAUDE.md` is 88 KB, loaded whole by every session. About 63 KB of it is decisions that matter to one folder.

**Build:**
- **Move, don't rewrite:** Engine decisions to `crates/core/CLAUDE.md`, Shell decisions to `src-tauri/CLAUDE.md`, Site decisions to `site/CLAUDE.md`, Interface decisions to `src/CLAUDE.md`, Lite decisions to `src/lib/web/CLAUDE.md`. Claude Code reads a folder's `CLAUDE.md` when it works on files there. Check that in one session before relying on it.
- **The root file** keeps the config, the hard rules, how work runs, the layers and the commands, with one line naming each moved section and its file.
- **Fix what points at the sections:** the skills, the reviewer, `PLAN.md`, `DESIGN.md`, `docs/`, and code comments that name a section.
- **Correct what is wrong** (the critique's finding 9): the canonical link and `robots.txt`, signing for 1.0, the site's checks, `github_events` as it then stands, and "Planned next".

**Acceptance.** Automated: `check`; a script run once that shows every line of the old file is in one of the new ones, apart from the corrections; the root file under 30 KB. Manual: none.

**Built:** 2026-12-23. The root file went from 88 KB to 25 KB.
- **No line was lost:** of the old file's 245 lines, 223 are in the new files word for word. The other 22 are headings, pointers and the corrections.
- **Claude Code does load them:** reading `src/lib/web/media.ts` brought in `src/CLAUDE.md` and `src/lib/web/CLAUDE.md`. A search doesn't, so the root file says to read a folder's file before planning a change there.
- **"Discord facts" stay in the root file,** since the engine, the window, Lite and the site all rest on them.
- **Also wrong, and fixed:** the planner spec compares 36,000 cases, not the 10,500 in two launch drafts.

### P8-T5: A trimmed .ts keeps its first seconds of picture [done 2026-12-23]
**Depends on:** none. **Model:** Opus. Found by P8-T2.

**Reproduced** (2026-12-23, plain FFmpeg 9.0.2): a 15 s H.264 `.ts` with a keyframe every 3 s, trimmed from 4 s for 6 s the way `command.rs` does it (`-ss` before `-i`), has no picture for its first 2.0 s: 119 frames of 180, under whole sound. The same video as an MP4 is right. The seek lands past the keyframe it needs, and what comes before the next one can't be decoded. Nothing is said, so with Replace the original goes to the bin. P8-T2 compares only where tracks end, so it doesn't see this.

**Build:**
- With `-ss` after `-i` the clip came out whole, but FFmpeg then decodes from the start of the file. Seek to well before the trim and drop the rest after decoding, or find the keyframe first. Measure what it costs on a long recording.
- Only for the formats that need it: try `.ts`, `.m2ts`, `.mts`, `.mpg` and `.flv`, and leave MP4, MOV and MKV as they are.
- Look at the same seek elsewhere: still frames, filmstrips, and a `.ts` trimmed inside a long still, which showed picture from after it (P8-T2).

**Acceptance.** Automated: an e2e encode of the clip above, trimmed between keyframes and after the last one, with its picture from the first frame and in time with its sound. Manual: none.

**Built:** 2026-12-23. The e2e test fails without the engine's part ("the picture starts at 1.966667 s") and without the stills' part.
- **Which formats:** `.ts`, `.m2ts`, `.mts`, `.mpg`, `.mpeg` and `.vob`, on FFmpeg 9.0.2 and 6.1.1 alike. FLV, AVI, WMV, MXF, OGV, WebM, MKV, MP4, MOV and 3GP were right and run the commands they did. The engine tells them by FFprobe's format (`MediaInfo::mpeg_clock`), so a renamed file counts too.
- **Find the keyframe, not a fixed distance back:** FFprobe lists the packets before the trim (`probe::lead`), 10 s back, then four times as far each time. Ten seconds would do for most recordings, and lose the picture of the rest without a word. With none found, or no answer, FFmpeg decodes from the beginning.
- **The last keyframe but one,** because a picture without whole keyframes (intra refresh) is built up from one to the next. With only one in reach it looks further back.
- **FFmpeg is told the file's clock** (`-copyts`, `-itsoffset`, `command::seek`) instead of working it out. A plain second `-ss` counts from the first track that is used. Muted or without mixing, a trim could then start late by as much as an unused track began early. `-start_at_zero`, tried first, had the same fault, and libx264's second pass failed with it ("more frames than 1st pass"), since the first leaves out the sound; the review found both. On FFmpeg 6.1.1 (Ubuntu 24.04's) a muted trim came out 1.4 s early besides (0.5 s for `.mpg`), and on every version a trim across a still of over 10 s lost its place.
- **What that costs:** where the clock jumps inside a trim (two recordings joined end to end), the trim holds what the clock says is in it. 10 s across a jump ahead came out as 5 s; it is said to be short and the original stays. Where the clock starts again instead, a trim up to the end of the first part can carry the second part's sound after it, and nothing is said. Before, both were filled with what came next. A `shortcut:` in `command::seek` says so.
- **"Sound only" is told the clock too:** it needs no keyframe, but on 6.1.1 such a trim began at the wrong time (a beep due at 0.04 s came at 0.53 s).
- **A trim from the very beginning** needs no seek and runs the command it did.
- **Stills and filmstrips** had the same fault and seek the same way. They go by the file's extension, because asking FFprobe what a file is would add 0.11 to 0.15 s to each.
- **Not done:** The bar can lag on these trims and jump at the end, since FFmpeg counts its progress from its first report under `-copyts`. A whole `.ts` with a still of over 10 s still loses picture (`docs/backlog.md`), and a trim that begins inside a still, of an MP4 too, shows nothing until the next picture; with Replace the original then goes, since only ends are compared (P8-T2).

### P8-T6: 0.9.8, ready for the owner's tag [done 2026-12-23]
**Depends on:** P8-T5, P5-T1, P5-T2, P4-T8. **Model:** Opus.

The way P6-T8 prepared 0.9.7, so that testers run what 1.0 ships before the wait for them ends on 10 January.
- **The version** (`npm run set-version -- 0.9.8`) and `CHANGELOG.md`'s `[Unreleased]` as `## [0.9.8]`, read against the commits since 0.9.7 and written for people who use the app.
- **A read of what the changes touched:** the guides, `docs/using-sub20.md` and `docs/testing.md`, for sound tracks, trims, short results and Lite.
- **CI, then `release.yml` run by hand on `main`.** Check its files, `latest.json` (every key, each with a signature) and the notes.
- **The whole engine once more on this machine,** with the graphics card: P8's test clips through `h264_nvenc`, whole and trimmed, since their tests encode on the CPU.

**The owner:** tags `v0.9.8` and publishes the draft. Publishing deploys the site.

**After:** the live site answers on every page and lists 0.9.8, and the update feed says 0.9.8.

**Acceptance.** Automated: CI and the dry run. Manual: none beyond the owner's tag.

**Built:** version 0.9.8. On `30397eb`, CI passed (run 51296138872) and so did the dry run (51296209572): 8 installers, 8 update keys in `latest.json`, each with its signature, and the notes as written. **Tagged at `3eb9f15` and published the same day** (release run 51479739575, site 51481282826); the live checks passed. More fixes went in before the tag. CI passed on `153ec28` (51418512473), the last of them, and both CI (51457501622) and the dry run (51457500518) on `3eb9f15`, which adds only text and the release files' new names:
- **Replace keeps the original where a trim runs into a gap** (`8621b7b`).
- **The window opens before FFmpeg answers** (`efcada8`): 0.12 to 0.15 s, against up to 50 s and more.
- **Six choices in Settings are saved** (`50ba2ea`): "Videos at once" and the watch's "Already there", two waiting times, "Profile" and "Originals". No release ever kept them, so nobody can have used "Delete them" or the "processed" folder from Settings yet.
- **"Already there" works for a folder that is already watched** (`af0d7e6`), and a newly chosen folder with more than five videos is asked about first. With the choice saved for the first time, it would have started them all.
- **"Delete them" can be picked for the first time, so the watch's other ways past a question were closed too:** switching on subfolders (`7002418`), and "Skip them" while the drive is away (`a98bb4c`). A last review of the whole watch against v0.9.7 found five more, all older (`dadd572`, `27b510e`): renamed clips and results, clips in line that kept the old "Originals", a folder chosen again, a drive that comes back, and an original that grew during its encode. What it still can start without a yes is in `docs/backlog.md`.
- **A trimmed result with no picture never replaces the original** (`6087cca`), an undamaged clip's case.
- **More went in than planned:** four side jobs from the backlog. The watch tries again after a full disk, an encoder list that didn't load isn't remembered, Options' numbers take a comma, and `h264_nvenc` aims lower on clips under 30 s (193 first tries over the limit down to 66, of 304).
- **On the graphics card:** 54 results from nine generated clips on the three NVENC encoders, whole and trimmed, all under the limit, with every damaged clip told as short (18 of 18). After that, 98 whole jobs for the short-clip aim (`record.md`, "First tries on short clips").
- **The guides, `using-sub20.md` and `testing.md`** were read against the changes; what was out of date is fixed (`2870381`).
- **Left for after it:** a trim that begins while the picture stands still shows nothing until the next frame, as it always has. The first fix failed its third review (it could fail jobs that work today and lose an original); a lighter one failed its review too, so it waits until after 1.0 (`docs/backlog.md`).

---

## Open questions
In `PLAN.md`.
