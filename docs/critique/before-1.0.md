# Critique before 1.0

2026-12-22, on `main` at `1f818aa`, three weeks before the planned release. The Phase 1 critique and the December research covered the app widely, so this one takes what they left: the plan itself, Phase 6's changes, Lite's encode path (`fit.ts`, `mix.ts`, `store.ts`), and the backlog items that touch a hard rule.

**Verdict.** The size limit held in everything read and run, and the code is in better shape than the plan. Two faults should be fixed before 1.0: mixed sound that comes out at the wrong time, and an original that can go to the bin after a broken result. The larger risk isn't code: no tester has reported on Sub20 yet, and the message asking them hasn't been sent.

**How to read it.** Ranked by what it costs if left. **Reproduced** was run on this machine that day, on generated clips; **read** was only read. S is under an hour, M a session. ⚖ changes something the owner decided.

| # | Finding | Evidence | Size | Where it went |
| --- | --- | --- | --- | --- |
| 1 | No tester has reported, and the plan's one step towards them is unsent | read | 10 owner minutes | `PLAN.md`, "The owner, now" |
| 2 | Mixed sound tracks can come out seconds early; in Lite one can also be cut off (⚖ only if 1.0 waits for it) | reproduced | S app, M Lite | P8-T1 |
| 3 | A picture that dies while the sound goes on passes as a good result, and Replace then bins the original | the result reproduced, the bin read | M | P8-T2 |
| 4 | 1.0 would ship engine changes that no released version has ⚖ | read | a release | `PLAN.md`, open question |
| 5 | The first outside feature request sat without a word, because the triage task has no run on record ⚖ | read | owner | `PLAN.md`, "The owner, now" |
| 6 | Lite is one click from the site's hero, has known faults, and its encode path has no test | the sound faults reproduced, the rest read | S and M | P5-T1, P5-T2 |
| 7 | The shipped profile "Smallest (AV1)" saves MKV, which Discord may not play | read | S to M | P8-T3 |
| 8 | Two tasks can't finish as written: P4-T8 and P6-T2 ⚖ | read | none | `PLAN.md`, open questions |
| 9 | `CLAUDE.md` is 88 KB, read by every session, and wrong in five places | read | M | P8-T4 |
| 10 | A clip wider than 4096 pixels always falls to the CPU at full size | reproduced | S to M | backlog |
| 11 | `npm run e2e` fails on an old `plan.wasm` and doesn't say why | reproduced | S | backlog |
| 12 | Three research findings had no home | read | none | backlog |

## The two faults

### 2. Mixed sound comes out at the wrong time

Mixing is on by default whenever a clip has two or more sound tracks. FFmpeg's `amix` joins what each track holds and ignores when it was meant to play, so a track that starts late, or has a hole in it, slides earlier.

| Clip (12 s, a beep on the second track) | Beep in the source | App | Lite |
| --- | --- | --- | --- |
| Second track starts at 3 s | 5.0 s | **2.0 s** | **2.0 s** |
| Second track has no packets from 3 to 6 s | 8.0 s | **5.0 s** | **5.0 s** |
| First track ends at 4 s | 8.0 s | 8.0 s | **never heard**: the sound stops at 4.0 s |

- **Cause, app:** `command::audio_input` (`crates/core/src/command.rs`).
- **Cause, Lite:** `Feed.#read` in `src/lib/web/mix.ts` skips what comes before the start and never pads what comes after it. The mixer also runs only while the first track has samples.
- **Fix, app, tried in plain FFmpeg:** `aresample=async=1:first_pts=0` before each track's `aformat`. Both clips came out right, whole (5.0 and 8.0 s) and trimmed by a second (4.0 and 7.0 s).
- **How common:** unknown. All 114 recordings in the owner's NVIDIA folder have one track each. A microphone switched on mid-recording, or a recorder that writes nothing during silence, would do it. Nothing tells the user. One track alone keeps its time in the app; in Lite it doesn't (found by P8-T1).

### 3. A picture that dies under its sound

P6-T5 compares the result's length with the plan's by the longest track. A 12 s clip whose video data was zeroed from 5 s on came out as 5 s of picture under 12 s of sound: reported as done, with no "ends early". Reading `engine.rs`, Replace then sends the original to the bin, and so does the watch's "Delete them". The bin keeps it recoverable, but nobody is told to look. The backlog already called this "worth a task", and no phase held it.

## The plan

### 1. Testers

- P3-T7 has no reports. GitHub counted 10 views of the repository from 9 to 21 December and no referrers; there is 1 star.
- The tester gate closes on 10 January, over the holidays, and the message is still on the owner's list. It takes ten minutes, and nothing agents build replaces it.
- **The owner's time fits.** What is queued up to 12 January adds up to about 60 minutes (an estimate), against six sittings of 15.

### 4. What testers run isn't what 1.0 ships

P6-T5 (when a job gives up, and what counts as short) and P6-T9 (the bitrate shown and used) landed after 0.9.7. P8-T1 and P8-T2 would add to that. Either a 0.9.8 goes out before 10 January, or 1.0.0 is the first release to carry them. ⚖ The owner put P6-T9 "for 1.0 and not 0.9.7" on 21 December; a 0.9.8 would bring it out earlier.

### 5. Y4dd/Sub20#9

Opened on 22 December: an optional first try at constant quality, off by default, with the size limit still enforced after it. It is a careful pull request that says an AI tool helped.
- **Nobody answered it.** 16 hours later it had no label and no acknowledgement. `CLAUDE.md` says the cloud task does both "within minutes"; that task is enabled and has no run on record.
- **What to do with it** is the owner's call (⚖), and its author hears it from the owner first.
- **What it asks for is real:** a short clip from a high-bitrate recording still fills 20 MB when less would look the same. P6-T3 fixed only clips that already fit.

### 6. Lite

- The December search research found that the big searches ("discord video compressor") are won by tools that run in the browser. Lite is that tool, needs no install and meets no SmartScreen warning. The plan has it last, "not started".
- Its known faults are live: the same size twice stops the size picker, returning visitors keep the old size list, and History shows though it is meant to be hidden.
- `fit.ts` carries two comments saying no spec covers it. One can: this critique ran the real `fit` in headless Edge through the e2e harness, on generated clips.
- **Agents have little to do until 10 January,** since what is left of Phase 4 waits on people or dates. This work needs nobody.

### 8. Tasks that can't finish
⚖ Phase 4 kept its design round by a logged decision (2026-12-09), and closing P6-T2 untried bends the rule that a must-pass check doesn't expire.

- **P4-T8** (the site's design round) accepts on "the gate", whose scripts have been gone from this machine since 12 December (P6-T7). The site had four critique rounds in November and a check of all 13 pages on 21 December.
- **P6-T2's** check waits on a clip from an iPhone 16 that nobody has. It is marked must-pass, which never expires, and building may run only one phase ahead of the oldest waiting must-pass check.

### 9. CLAUDE.md

About 63 of its 88 KB are the Engine, Shell, Lite, Site and Interface decisions, loaded whole by each worker for a task that touches one. Wrong today:
- "No canonical link until there is a domain" (every page has one since P6-T7), and "No `robots.txt`" (the root page has one);
- "Code signing for 1.0" (1.0 ships unsigned, owner, 2026-12-09);
- the site's checks, whose scripts are gone;
- `github_events`, "within minutes" (finding 5);
- "Planned next": "v0.9.0 to v0.9.3 are out", and the owner taking Linux on Arch.

## Smaller

- **10. Very wide clips.** A 10 s 5120×1440 clip at 60 fps and 20 MB: `h264_nvenc` says "Width 5120 exceeds 4096", and `libx264` finishes in 7.2 s. The result is right, only slower, and the plan names an encoder that can't run. Lite already plans within its encoder's limit (`plan_within`).
- **11. The old `plan.wasm`.** The planner spec failed here on a file from 15 November, and passed once rebuilt. CI builds it fresh, so only a local run misleads.
- **12. Lost findings.** The research's items 12, 16 and 17 were in neither the backlog nor a phase. `docs/research/` isn't committed, so worktrees can't read it, and it names other projects, which the credit rule keeps out of the repository.

## Good, and left alone

The strict-limit loop, `place` and its patience with locked files, stray clean-up, the tag filter on the log, the capped plan, and the sign-in and uninstall hooks: all read, with nothing found.

## Not checked

- **Checks run:** `npm run check` passed. `npm run e2e` had the one failure in finding 11; after the rebuild only that spec was run again.
- **Not run:** `cargo test --workspace`, the installed app, Replace with the real bin, and anything in Discord.
- **Not opened:** `notify.rs`, `watch.rs`, the workflows, most Svelte components and the site.
- **Y4dd/Sub20#9:** only its engine half was read, as a diff. It was not built or run.
