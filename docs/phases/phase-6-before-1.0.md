# Phase 6: Safe before 1.0

**Status:** see `PLAN.md`. **Runs before Phase 4's release (P4-T7)**, out of number order. **Depends on:** none. **Read first:** `CLAUDE.md`

## Goal
The faults the December research found are fixed, the public words are true, and 0.9.7 is out before anyone new is asked to try Sub20. Serves priorities 2 and 3.

## In scope
The nine tasks below. T1, T2 and T3 hold 0.9.7. T4 to T6 go into it if they have landed, and otherwise into 1.0. T9 is for 1.0.

## Out of scope
New features (Phase 7). Encoder tuning. Lite beyond T1 and T2's halves.

---

## Tasks

**Order:**
- **Wave 1:** T1, T3 and T7, one session each.
- **Wave 2, as each session frees up:** T2 after T1 (both change `command.rs`), T4 after T3 (both change `engine.rs`), T6 after T7.
- **Wave 3:** T5 after T4. T8 once T1 (with its diagnostics follow-up), T2, T3 and T7 have landed. T9 after T5, and never on `main` before T8 has named the commit to tag.
- **Shared files:** T2 and T3 both touch `engine.rs`; whichever lands second rebases. Only T7 edits the README and the site.
- **Check budget:** about 3 of 30 minutes (T2's phone clip, if anyone has one).
- **Source:** the research of 2026-12-21. "Reproduced" means the Main Agent ran it through the `compress` example that day, FFmpeg 9.0.2, on generated clips.

### P6-T1: A result never carries the source's location [done 2026-12-21]
**Depends on:** none. **Model:** Opus.

**Reproduced:** a clip with `location=+51.5000-000.1200/` in its metadata came out of the engine with `location` and `location-eng` still set. Nothing in the engine passes `-map_metadata`, and 0.9.6 is the same. Android phones probably store location this way (not checked), so a clip posted to Discord can say where it was filmed.

**Build:** drop the source's metadata from every result: `command::build` (both passes, video and audio-only) and `cut.rs`'s copy, since a result made before this fix may be cut later. Check the per-stream tags and chapters too, and keep what playback needs (rotation is applied in the filters; colour tags are set by us). Lite: check what Mediabunny copies from the source, and drop it if it copies any. If the site or README says anything about metadata, give the line to T7.

**Acceptance.** Automated: a unit test on the arguments, and an e2e encode and an e2e cut whose source has a location and a title and whose result has neither, in MP4 and MKV. Manual: none.

**Built:**
- **Engine:** one constant, `command::NO_METADATA` (`-map_metadata -1 -map_chapters -1`), on every command `build` makes and on `cut.rs`'s copy. `-map_metadata -1` alone clears the file's and the tracks' tags, and with them the timecode track MP4 made from one; chapters need their own flag. The track's language goes too, since nothing in Sub20 or Discord uses it.
- **Test:** `a_result_never_says_where_its_source_was_filmed` looks for a title, a location, a track name and a chapter in the file's bytes and in FFprobe's output (FFmpeg writes an MP4's location in binary). It cuts the tagged clip itself, because a result encoded now has nothing left to drop. It fails with the flags turned back.
- **Lite had it too:** Mediabunny copied the title, the location, and each track's name and language. Checked by hand in headless Edge on a tagged MP4 and MKV through `lite-lab.html`: all there before, none after. No spec guards it, so check again when Mediabunny is updated.
- **T7:** neither the site nor the README says anything about metadata.
- **The log too (follow-up, 2026-12-21):** FFmpeg prints the source's tags, the location among them, into the job's log. `ffmpeg::WithoutTags` takes them out where `run_ffmpeg` reads the lines, so Show log, Copy diagnostics and a failure's message are all covered; Copy diagnostics alone would be too late, since the window keeps the last 400 lines and can lose a list's heading. It keeps the few indented lines FFmpeg writes about the video itself (`Duration`, `Stream #` without its language, side data, the stream mapping, the formats two filters couldn't agree on) rather than naming what to drop, so a tag FFmpeg prints elsewhere is dropped too. Known limit, in a `shortcut:` comment: a tag whose name holds a line break or starts like one of those lines gets through. The file's name and folder stay. `crash.log` holds only panic messages, and the other FFmpeg runs print errors only. The test, `the_log_never_says_where_the_source_was_filmed`, reads the report of a job that works and one that fails, in MP4 and MKV.

### P6-T2: A sound track FFmpeg can't decode doesn't stop the job [done 2026-12-24, not tried on a real iPhone clip]
**Depends on:** P6-T1. **Model:** Opus.

**Reproduced:** a clip whose second track is `apple_apac` fails on the GPU and again on the CPU ("Decoding requested, but no decoder found for: apple_apac"), and nothing is saved. `probe.rs` counts every sound track, and `command::audio_input` mixes them all by default. The same clip works with the first track alone. iPhone 16 and newer are reported to record such a track by default; no real clip has been tried.

**Build:**
- **Engine:** when a mix fails because a track can't be decoded, try again with the tracks that can be, and say so in the job's log. Don't rely on a list of codec names: FFmpeg names this one and still can't decode it. Prefer a rule that holds for any FFmpeg version. It must not count as a hardware failure, so the job stays on the GPU.
- **If the only track can't be decoded,** save the video without sound and say so on the finished clip, rather than fail.
- **Lite** (`web/fit.ts`, `web/mix.ts`): skip tracks whose `canDecode()` is false. Same rule.
- **The count** behind "The 2 sound tracks are mixed into one" matches what was mixed.

**Test clip:** generate a MOV with two AAC tracks, then rename the second track's `mp4a` sample entry to `apac` and its `esds` box to `dapa`. FFprobe 9.0.2 then reads it as `apple_apac`. An older FFmpeg (CI) may name it differently; the test must hold there too.

**Acceptance.** Automated: an e2e encode of that clip that lands with the first track heard, on the encoder it started with; Lite's half through its unit seam. Manual, must-pass only if the owner gets a clip: one iPhone 16 or newer video on default settings compresses with sound. No clip turned up, and the owner closed the check untried (2026-12-24). **Blocks:** none.

**Built:**
- **Found before planning, not retried after a failure.** `probe` leaves out the tracks FFmpeg can't decode, so the plan's count, its bitrates (a silent result gives the sound's share to the picture) and the window's facts are right before the job starts, no hardware fallback is spent, and a two-pass job doesn't lose its first pass. `engine.rs` is unchanged.
- **The rule:** FFprobe gives no `sample_fmt` for a track it has no decoder for, whatever it calls the codec. That only raises the suspicion; a 0.1 s decode settles it, and a check that times out or can't start keeps the track. Ordinary clips have no such track, so they cost nothing more. A decoder that opens and then fails on every packet isn't caught.
- **The test clip** is made by renaming boxes, as above, with the unreadable track second, first, both, and second in a two-pass job. The encoder is the automatic one, so a machine with a GPU checks that the job stays on it.
- **Lite was worse than failing:** with the unreadable track second it failed, and with it first it saved a silent video though the other track could be read. `sortSound` (`mix.ts`) picks among the readable ones. Checked by hand in headless Edge on the same clips; its unit test uses tracks that only say whether they can be decoded.
- **The window:** the facts say "1 sound track can't be read", and a clip left with none says so when it is finished.

### P6-T3: A clip that already fits doesn't grow [done 2026-12-21]
**Depends on:** none. **Model:** Opus.

**Reproduced:** an 11.45 MB (10.9 MiB) 1080p60 clip at 20 MB came out at 20.00 MB; a 0.5 MB clip came out at 2.28 MB. The planner fills the limit and never looks at the source's bitrate (`MediaInfo::video_kbps`). The window then says "down from 11 MB" (`Stage.svelte`).

**Build:**
- **The words:** "down from" only when the result is smaller. Otherwise say the size alone.
- **The cap:** don't ask for more bitrate than the source justifies. Take the kept part's share of the source, allowing for the codec change (a hard case is HEVC or AV1 to H.264, which needs more bits for the same picture) and headroom for a busy stretch in a trimmed clip. Measure the headroom on real and generated clips and record it in `record.md`; don't guess it. Unknown source bitrate means no cap.
- **Where:** the two research reports disagree. `first_aim` is the precedent for a rule applied in the engine only, which leaves the plan, the verdict, `mock.ts` and the planner spec alone; capping in `plan.rs` would also change the picture size and the verdict. Start from the engine, and check the size the window promises before compressing isn't then misleading.
- **A typed bitrate** stays as typed. The strict limit and its retries are unchanged.

**Acceptance.** Automated: unit tests for the cap (no source bitrate, trimmed, codec change); an e2e encode of a clip that fits, no larger than its source plus the measured headroom; a window spec for the words. Manual: none, unless the headroom can't be settled by measurement; then one taste step.

**Built:** 2026-12-21.
- **Words:** `downFrom` in `Stage.svelte` says "down from" only when the result shows as smaller, in the chip and to a screen reader.
- **Cap:** `plan::source_cap`, applied in the engine's `aim` beside `first_aim`, so every start from the plan gets it, two-pass Max included. The plan, the verdict and `mock.ts` are unchanged. It is the source's bitrate times the encoder's headroom (1.5 on NVENC, 2.5 elsewhere), times the planner's codec weight when going to an older codec, times 1.5 when trimmed, and never under what the planner calls sharp for the picture (the review found that slides and screen recordings, which average next to nothing, came out blurred). Measured on real clips with VMAF, and the trim figure from their packet sizes (`record.md`, "A clip that already fits"). A codec other than H.264, HEVC or AV1 gets no cap, like an unknown bitrate.
- **It bounds growth; it doesn't end it.** The same codec may come out about 1.5 times larger on NVENC and 2.5 on the CPU, and HEVC or AV1 to H.264 more. A source already at a low bitrate can grow several times, up to the limit, because the cap never goes under the sharp rate (a busy 1 Mbps 1080p60 clip grew 4 times in the review). A 10.9 MB HEVC clip still comes out at 19.8 MB at the 20 MB size, because H.264 needs that for the same picture.
- **The window promises no size** before compressing, but its plan row names the planned bitrate, which is too high where the cap binds ("18.8 Mbps" for a clip encoded at 6.8). Fixing that changes what the plan says, so it is left for the owner.
- **Not in Lite,** which still fills the limit.

### P6-T4: A crash or a locked file never costs a result or leaves a stray [done 2026-12-21]
**Depends on:** P6-T3. **Model:** Opus.

Two findings from reading the code, **neither reproduced: write the failing test first, and drop the half that can't be made to fail.**
- **Strays:** a killed process, a panic (`panic = "abort"`) or a power cut leaves `.{stem}.{id}.part.{ext}` beside the user's videos. The next start clears only the scratch folder. Record each partial's path where the next start can find it (a cut makes one too), then delete those files and only those: the recorded path, with Sub20's own name form, never a search of the user's folders.
- **Locks:** `output::place` renames a finished encode once. If an antivirus or indexer holds the file for a moment, the job fails and `Cleanup` deletes the encode. Give the rename the patience deleting already has (`patiently`), and check `write_atomic` in `settings.rs`, which has the same single try for settings, history, the bench and the watch's memory.

**Acceptance.** Automated: a test that holds the file open for about a second while the result is placed (Windows), and one that starts with a recorded stray and a look-alike it must not touch. Manual: none.

**Built:** 2026-12-21. Both halves were made to fail first.
- **Locks, reproduced:** with the file held open for a second, saving a result failed with error 32 and `write_atomic` with "Access is denied"; a replaced original's result kept the name `clip-2.mp4`. All three renames now go through `patiently`, moved to `settings.rs` so the planner build has it. It retries anything but "not there" and "name taken", for about five seconds. `place` lets go of the naming lock between tries, so other jobs can save meanwhile.
- **Strays, reproduced:** killing the `compress` example mid-encode left its partial, and FFmpeg went on writing it to the end of the clip. The path is noted in the job's own scratch folder rather than in a shared list, so there is nothing to lock or migrate, and it goes with the folder. Cuts have a scratch folder now too.
- **The next start** lists the scratch folders at once and clears them on a thread, because the orphaned FFmpeg or a slow drive can hold it up. In a real kill it waited 2.1 s for FFmpeg, removed the one stray and left a look-alike alone. What can't be removed keeps its note.
- **Not done:** the orphaned FFmpeg itself still runs on after a kill, and a lock longer than five seconds still costs the result. A stray from a version before this one has no note, so it stays.

### P6-T5: Failures that aren't the graphics card's, and results cut short [done 2026-12-21]
**Depends on:** P6-T4. **Model:** Opus.

From reading the code, **not reproduced: failing test first.**
- **No pointless second encode:** a full disk, a folder that can't be written or a source that has gone still sends a GPU job to the CPU before the user hears why. Ask `advice`'s checks before falling back, and before retrying with CPU decoding. This narrows "a hardware failure mid-job falls back to the CPU"; it doesn't overturn it.
- **Short results:** if FFmpeg stops early on a damaged source and still reports success, the job reports the planned length. Compare what was encoded with the plan. When it is clearly short, keep the original (Replace, and the watch's "Delete them"), and say so. Allow for sources whose stated length is a little wrong.

**Acceptance.** Automated: an e2e test for each, with a truncated source for the second. Manual: none.

**Built:** 2026-12-21. Both halves were made to fail first.
- **Pointless encodes, reproduced:** with the results folder removed as the encode began, FFmpeg ran three times (GPU, GPU without hardware decoding, CPU) before the job said so. `advice::not_the_encoders` now ends it after one. A refusal has to be the file's or the folder's, because VAAPI's device can say "Permission denied" too, and that one still falls back.
- **Short results, reproduced:** an MP4 or MKV cut at 40% of its bytes, or filled with zeros from 60%, came out at 8 s or 12 s of 20 with exit code 0, reported as 20 s; with Replace on, the original would have gone to the bin. A trim past the damage saved an empty 261-byte file as a success; it fails now.
- **What counts as short:** `record.md`, "Stated lengths". The result is still saved, since it is what can be had, but never takes the original's place or name.
- **Where it is said:** the stage, both lists in History, and the notice for a single watched clip. A notice for several clips doesn't single one out; History does. The words are "ends early", because Cut is the name of an action.
- **Not done:** a picture that stops while the sound goes on isn't noticed (the longest track counts). The other way round, some healthy sources are said to end early, and Replace leaves them: a stated length that is a dropped track's (muted sound, subtitles, or the picture's with "sound only"), a Matroska file whose timestamps start late, and a silent clip that stands still for most of its length. The message says "may be damaged" for that reason, and gives how much is missing. Lite doesn't compare lengths; it never touches the original.
- **The full-disk e2e test** runs on Linux only (a link to `/dev/full`); it passed in CI.

### P6-T6: Numbers in: a size typed with a comma, and no NaN on screen [done 2026-12-21]
**Depends on:** P6-T7 (the same session, no shared code). **Model:** Sonnet.

- **A comma:** "9,5" in the dock's size picker does nothing, and in Settings clears the field and adds nothing (`Dock.svelte`, `SettingsSheet.svelte`, both `Number(...)`). One shared parser in `format.ts` that takes a comma or a point and an optional "MB" or "GB". When it can't read the text, keep it in the field and say what is wrong, in words a screen reader gets too.
- **NaN:** `span` and `remaining` in `format.ts` show `NaN` for a non-finite time and nonsense for a negative one. Make them show zero, as `clock` does. Delete the backlog entry (found in PR #6).

**Acceptance.** Automated: `format.test.ts`, and window specs for both fields. Manual: none.

**Built:** `readSize` in `format.ts` gives the MB or a sentence saying what is wrong; both fields show it under the text (`role="alert"`, `aria-invalid`, `aria-describedby`) until the next keystroke.
- **"1,024" is asked about, not guessed:** it is 1024 to some and just over 1 to others.
- **Over 50 GB is said in both fields.** The dock used to lower it without a word, and Settings dropped it on saving.
- **The same size twice** isn't added again. Lite keeps the list as given, and a repeated size stops the list from drawing.
- **The dock's "MB"** hides once a unit is typed.
- **Not changed:** the number fields in Options still take only a point (`OptionsSheet.svelte`, `number`).

### P6-T7: The public words are true, and three guides worth finding [done 2026-12-21]
**Depends on:** none. **Model:** Opus.

One session, because both halves edit the same pages. Commit them apart. Nothing is deployed until 0.9.7.

**True first** (README, `site/`, `docs/launch/`, `docs/testing.md`):
- **Linux is untested** (owner, 2026-12-21: skip the Arch check and say so). Say it wherever Linux is offered for download: the Linux builds pass automated tests, but nobody has tried the installed app on a Linux desktop yet. Short, in the download section, the download page, the README's Install and "What has and has not been tested", and every `[[ARCH]]` marker in `docs/launch/`. The README's older "app launched on Linux" was a development run; keep it only if it can't be read as the installed app.
- **Signing isn't being set up:** no application has been made (owner, 2026-12-21). The README and the code-signing page say "being set up"; say "not signed", and that signing is planned. The page itself stays, since SignPath asks for one.
- **The encoder's floor:** `show-hn.md` and the README say about 600 and 691 kbps; the later measurement is about 620 and 712 (`record.md`). The README also leaves out the step to a smaller picture before the CPU.
- **SVT-AV1:** the write-up says it lands at 60 to 69% on some clips. That was before `undershoot-pct=5`: add what changed (`record.md`, "SVT-AV1 held to its bitrate").
- **The folder watch** offers AMD's folder too: the README's watch line and `index.astro` leave it out.
- **Show HN is a fact sheet:** Hacker News's [guidelines](https://news.ycombinator.com/newsguidelines.html) ban generated and AI-edited text. Turn the drafted comment in `show-hn.md` into facts and figures for the owner to write from, and say so at its top.
- **The calendar** in `docs/launch/README.md` becomes the one in P4-T3's note (one post a week from 26 January 2027).
- **Backlog 17** (SVT-AV1) is done: delete it.

**Then three guides,** the searches a new site can win. Keep each address. Facts new to a page come from Discord's own pages, read that day, or from `record.md`. No padding.

| Guide | Search | Title | H1 |
| --- | --- | --- | --- |
| `hevc` | does discord support hevc / h265 | Does Discord support HEVC (H.265)? Yes, but not on every device | the same |
| `file-too-large` | discord file too large, 20 MB limit | Discord file too large? The 20 MB limit and how to fit it | Discord file too large? What the limit is, and how to fit it |
| `nvidia-instant-replay` | nvidia clip too big for discord | NVIDIA Instant Replay clip too big for Discord? Fix it | NVIDIA Instant Replay clip too big for Discord |

- `file-too-large` gets a short "What changed" (the limit was 10 MB earlier in 2026), for people who still search 8, 10 and 25 MB. Read the date on a Discord page first; the research found two.
- `nvidia-instant-replay` gets real sizes from `record.md`, called NVIDIA app recordings.
- Update `guides.ts`, and `checked` only after rereading the guide against the app.
- **A canonical link** on every page, naming itself (owner, 2026-12-21). The host's root page is a repository of its own, made by the Main Agent.

**Acceptance.** Automated: the site builds, `copy-lint` and `check.mjs` as P4-T2 ran them; `grep` finds no "500 MB" for a server, no "being set up", and no `[[ARCH]]`. Manual: none; the owner reads the write-up before 0.9.7 is published, because publishing puts it live.

**Built:** three commits: the words, the guides, the canonical links. Nothing is deployed.
- **Linux:** one sentence everywhere, "Sub20's automated tests pass on Linux, but nobody has tried the installed app on a Linux desktop yet." It says "Sub20's tests", not "the Linux builds", because CI tests the code on Ubuntu and never runs the deb, rpm or AppImage. A Linux visitor's hero and close buttons download the .deb directly, so they carry a short form too (`SmartScreenNote.astro`).
- **Signing:** the public pages say "planned" and don't name SignPath, since no application exists. The owner's own words for the warning ("not code-signed yet") are unchanged.
- **Show HN:** no draft title or comment is left, only a table of figures with their sources. It also says to expect the question about AI.
- **The guides:** the HEVC guide's title and H1 changed on the Main Agent's word: people who find it ask whether Discord supports HEVC, so it answers that first and keeps "not playing" as a section. Discord's File Attachments FAQ gives "August 2026", so the page says that and not the 13th, which is only on X. 8 and 25 MB are named as numbers other pages say, never as Discord's past limits. Discord's codecs page doesn't mention HEVC, so the reason one computer plays it and another doesn't is worded as our reading.
- **The nine clips** in the NVIDIA guide were called Instant Replay clips; `record.md` calls them NVIDIA app recordings, so the guide does now.
- **Canonical links:** every page names its own address, `SITE_URL` and `BASE` included, in a third commit.
- **Checks:** `copy-lint` and `check.mjs` were **not run**: the taste skill's scripts are gone from this machine since 12 December. What ran instead covers less (the Main Agent accepted it, 2026-12-21): a throwaway Playwright pass over all 13 pages at six widths, as a Windows and as a Linux visitor, for sideways overflow, text past the screen, console errors and dead links; and a read of the built HTML for one `h1`, unique titles and descriptions, and the canonical link, at `/` and `/Sub20`. Compared with a build of `origin/main`, nothing new. Already there: the changelog page has two `h1`s. No tool checked the wording.

### P6-T8: 0.9.7, ready for the owner's tag [done 2026-12-22]
**Depends on:** P6-T1, P6-T2, P6-T3, P6-T7. **Model:** Opus.

The way 0.9.6 went out. The version, `CHANGELOG.md` for people who use the app (say plainly that results no longer carry a clip's location, and that older results may), CI, then `release.yml` run by hand on `main`. Check the dry run's files and `latest.json`. Read `docs/testing.md`'s first steps against the build.

**The owner:** reads the write-up, tags `v0.9.7`, publishes the draft. Publishing deploys the site.

**After:** check the live site (100 MB for boosted servers, the Linux line, the write-up answers 200) and that the installed 0.9.6 is offered 0.9.7.

**Acceptance.** Automated: CI and the dry run. Manual: none beyond the owner's tag.

**Built:** version 0.9.7. Still to come after this commit: CI and the dry run on it (in the task's report), the owner's tag and publishing, then "After" above.
- **The changelog** also covers phases 2 and 3, which had never been written up: originals the watch deletes now go to the bin, results that could replace each other, the smaller-picture step on the card, and more. Entries about tests are gone. An old result can't be cut (only this session's can), so the notes say to compress it again. `docs/testing.md`'s labels were read against the source and all match.
- **The notes on each release** (`collect-release.mjs`) still said signing "is being set up". They now say it is planned, and that nobody has tried the installed app on Linux.
- **The location, end to end:** generated MP4, MOV and MKV clips with a location, title, author, track name and chapter went through the engine on `h264_nvenc`, `libx264` and `hevc_nvenc`, and through a cut. None of it was in the 12 files (their bytes and FFprobe), the job events or the diagnostics text; the same search finds it in the sources and in FFmpeg's raw log.

### P6-T9: The bitrate shown is the bitrate used [done 2026-12-21]
**Depends on:** P6-T3, P6-T5, P6-T8. **Model:** Opus.

Added on 2026-12-21 (owner: for 1.0, not holding 0.9.7). P6-T3 caps the bitrate in the engine (`plan::source_cap`), so the plan row (`Stage.svelte`, both places) can name a figure the encode won't use: "18.8 Mbps" for a clip encoded at 6.8.

**Build:**
- **The number shown before compressing is the capped one.** The cap depends on the encoder (1.5 times on NVENC, 2.5 elsewhere), so the plan has to be told which encoder will run: `options.encoder`, or the one `Report::best` picks. If the job later falls back to the CPU, the shown number may differ from the encode's; that is accepted.
- **One home for the rule.** The window doesn't work the cap out for itself, and the engine doesn't apply it twice.
- **Everything else in the plan stays:** picture size, sound, verdict and notes. The cap never goes under the sharp rate, so a capped plan keeps a sharp verdict; a test holds that. A typed bitrate isn't capped. `first_aim` stays out of the shown number: it is a margin, not the plan.
- **`expected_bytes`** follows the shown bitrate if anything shows or uses it; check who reads it.
- **`mock.ts`** copies the rule, and `e2e/planner.spec.mts` compares capped clips too.
- **Lite** still fills the limit. If the cap in the plan reaches it with no separate rule, take it, and delete its backlog entry; otherwise leave that entry.
- Correct CLAUDE.md's Engine decisions and P6-T3's comments, which say the cap is the engine's and not the plan's.

**Acceptance.** Automated: a unit test that the plan's bitrate equals the engine's starting bitrate before `first_aim`, for capped, uncapped, trimmed and typed cases; the planner spec; a window spec for the plan row. Manual: none.

**Built:** 2026-12-21.
- **One home:** `Plan::for_encoder` applies the cap to a plan already made, and `source_cap` is private to it. A step after planning, not an argument of `plan`, because the picture and the verdict are chosen from the full budget, and because a fall back to the CPU needs the uncapped plan again (2.5 times, against NVENC's 1.5).
- **The engine starts where it did:** `plan::first_try` is the lower of `first_aim` and the cap, as before, so no result changes.
- **Which encoder:** `Engine::estimate` picks it with the job's own rule (`choose_encoder`), so an encoder switched off in Settings counts. It never waits for the encoder test, which takes seconds at startup: it gives the uncapped plan until then, and the window plans again when the report arrives or an encoder is switched.
- **`expected_bytes`** is read only for "sound only" and by the mock's simulated encode; it follows the capped bitrate anyway.
- **Lite** isn't reached without a rule of its own, so its backlog entry stays, with what is missing.

---

## Open questions
- None.
