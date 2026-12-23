# Phase 5: Sub20 Lite past its gate

**Status:** see `PLAN.md`. **Depends on:** Phase 0 (P0-T3's seam). May run beside Phases 3–4 in idle time. **Read first:** `CLAUDE.md` (Lite decisions), [`../plans/4-lite.md`](../plans/4-lite.md)

## Goal
Lite's results stay under the limit across real clips, browsers and GPUs, and people are pointed at it. Serves priority 4.

## In scope
T1 and T2 below, which need nobody and fit the idle weeks before 1.0 (taken 2026-12-23, owner; from [`../critique/before-1.0.md`](../critique/before-1.0.md)). Then, as an outline, from the archived plan 4: real clips through lite-lab on this machine (4.1; 13 NVIDIA clips passed in November, OBS, iPhone and Android clips are missing), a way to test on other devices (4.2, written as part 9 of `docs/testing.md`), reading the results (4.3), pointing people at Lite once the gate passes (4.4), and the browsers, cards, Discord and a phone end to end, in one batched sitting.

## Out of scope
VP9 and cutting a result in Lite (backlog) unless the critique picked them. Pointing people at Lite before its gate passes.

---

## Tasks

**Order:** T1, then T2 (both may touch `src/lib/web/`). T2 after P8-T1, whose sound fix it tests. The rest is written when the gate's testers and clips are in reach. **Check budget:** none for T1 and T2.

### P5-T1: Lite's known faults [done 2026-12-23]
**Depends on:** none. **Model:** Opus.

Lite is one click from the site's hero. Three faults from the backlog, each small:
- **The same size twice** (added before P6-T6) stops the size picker and Settings from drawing. Drop repeats when the settings load (`loadSettings` in `web/backend.ts`), as `tidy()` does on the desktop.
- **The old size list:** a returning visitor still sees 500 MB and not 100 MB. Move an untouched old default list on, as `tidy()` does. A new visitor gets 10, 20, 50 and 100 MB, the desktop 20, 50, 100 MB and 1 GB: make them the same, or write down why not.
- **History shows,** though `can.history` is false: nothing in the window reads the flag (`TitleBar.svelte`, and the `h` key if it opens it).

**Acceptance.** Automated: a unit test for the loaded settings (repeats, an old list, an edited one), and a `?lite` window spec that History isn't offered. Manual: none.

**Built:** 2026-12-23.
- **Lite's settings are a file of their own** (`web/settings.ts`), which `node --test` can run: `settingsFrom` drops a repeated size, puts the list in order and moves an old default on.
- **The same sizes as the desktop:** 20, 50 and 100 MB and 1 GB, read from `DISCORD_TIERS`, so the picker names every one. 10 MB was the free limit before August 2026. 1 GB works in Lite: a 49 MB clip of 20 s came out at 228 MB in 4 s, written to disk, and at 500 MB, which Lite offered before, it did the same. That it grew at all is the backlog's "Lite still grows a clip that already fits".
- **Both lists Lite has started with move on** (10, 20, 50, 500 and 10, 20, 50, 100). Someone who edits their list into one of these gets the current one back at the next visit, as on the desktop (a `shortcut:` comment says so).
- **`can.history` hides the button.** Only the title bar needed it: `h` moves the playhead, and the other ways into History belong to the folder watch. Lite's own history list went with it, since nothing could show it.
- **Tests:** `settings.test.ts`, and two `?lite` window specs: no History, and Settings drawn from a list with a size kept twice, which fails without the fix.

### P5-T2: Lite's encode path under test [done 2026-12-23]
**Depends on:** P5-T1, P8-T1. **Model:** Opus.

`fit.ts` says in two comments that no spec covers it, and Mediabunny updates are checked by hand. The critique ran the real `fit` in headless Edge through the e2e harness: open `lite-lab.html`, set the file, import `fit`, `probe` and the planner in the page, and read the result back with FFprobe.

**Build:** one spec on clips FFmpeg generates, small enough for CI:
- under the limit, with the length asked for, whole and trimmed;
- no title, location, track name or language from the source, in MP4 and MKV;
- a sound track that can't be read is left out (P6-T2's renamed boxes);
- P8-T1's three clips have the beep in its place;
- a PQ clip isn't grey.

**Two faults P8-T1 found, fixed here because the spec can hold them:**
- **One sound track with a hole plays early:** what follows a 3 s hole comes 3 s early, through Mediabunny's own path. `mix` already keeps time, so send such a clip through it.
- **A trimmed MPEG-TS clip begins with a moment of nothing:** the trim counts from the file's own clock (1.4 s in the test clip), so a result opened with 0.4 s of nothing.

Skip with a reason where the browser encodes no video, and say in the report whether CI's Chrome does. Delete the two `shortcut:` comments the spec answers.

**Acceptance.** Automated: the spec, here and in CI's Window job. Manual: none.

**Built:** 2026-12-23.
- **`e2e/lite.spec.mts`** drops each clip on Lite's own backend and compresses it, rather than calling `fit`, so the plan, the refusal of anything over and the stage's still frames are under it too. FFprobe and FFmpeg read the results. Each line it guards was broken in turn (tags, track names, languages, Mediabunny's pick of the sound, the hole, the MPEG-TS clock, the still frames, HDR), and a test failed each time.
- **CI's Chrome encodes,** H.264 and AV1 on the processor, with sound as Opus, so nothing skips there. It decodes no HEVC, so the HDR clip is VP9. The size test's clip is one that encoder can fit: on a noisier one it was still 3% over after three tries, and Lite saved nothing, as it should. The Window job installs Ubuntu's FFmpeg, and a missing FFmpeg fails there instead of skipping.
- **One sound track with a hole goes through `mix`** (`hasHole`), found by its packets' times, once a job. An MP4 answers at once; an MKV or MPEG-TS is read through for it, 4 to 7 s for 3.8 GB, and Cancel works meanwhile. None of the owner's 114 recordings has such a hole (the worst strays 0.03 s, against 0.1), so an ordinary clip keeps Mediabunny's path. That holds with mixing off too.
- **An MPEG-TS clip is counted from its first picture or sound** (`clockStart`), in its length, its still frames and filmstrip, and its trim. Its length was wrong as well: a 6 s clip read as 7.4 s, and one cut from a stream at 5,000 s as 5,007 s. Other clips stay on their own clock, because that is the clock Chromium plays an MP4, MKV or WebM on (checked with ones whose first picture is at 1.4 s); it doesn't play MPEG-TS.
- **Both `shortcut:` comments** about checking by hand after a Mediabunny update are gone: run the spec.
- **The review's finds, fixed:** Cancel was ignored during the hole check and the encode then ran to its end (it could be before too, in a shorter gap); packets that share one time, in an MKV with laced sound and no stated length, read as a hole and lost sound; an MPEG-TS that begins just before its clock starts over (26.5 hours) came out empty.
- **Left as it was:** an MPEG-TS cut between keyframes has no still frame until its first keyframe.

---

## Open questions
- None yet.
