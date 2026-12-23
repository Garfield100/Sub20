# Backlog

Work found along the way that no phase holds yet: audit findings past a phase's three fix tasks, flaky tests, ideas. Each entry: **a bold title** (source, date), then what and why in a few lines. The next phase's planning reads this; check-free entries are what idle workers and nightly `/goal` runs take. Delete an entry in the commit that does it.

**Unpicked from the Phase 1 pick list** (P1-T6, owner, 2026-12-09; numbers are `docs/critique/pick.md`'s).
- **18. No notice when a manual batch finishes** (`features.md` 7): now P7-T2.
- **19. The plan row and dock wrap badly at 900×620** (`ui.md` 9, 12). S. The plan row (9) → #3.
- **21. Write the as-built design differences into `src/CLAUDE.md`** (`ui.md`, "as built"): documentation only; the owner's call on each.

**The address on a subdomain** (plan 5's 5.4, set aside again by the owner, 2026-12-09): `sub20.amjad.sh` in place of `y4dd.github.io/Sub20`. Moving restarts search indexing.

**Plan 6, after 1.0** (archived `docs/plans/6-after-1.0.md`, 2026-12-08). Read there for detail; each becomes a task only when a phase takes it.
- **Package managers** (6.1): winget is P7-T4. Scoop, Flathub, AUR, one at a time.
- **Smaller things asked for or left over** (6.4).
- **New features** (6.5), with **words in one place** (3.7: the window's strings in one module, ready for translation; no behaviour change).
- **Lite: VP9, and cutting a result** (`src/lib/web/CLAUDE.md`, "Not in Lite yet").

**From the Phase 1 critique, not on the pick list** (P1-T6, 2026-12-08). Each line names its finding in `docs/critique/`, which has the evidence and the fix. The pick list's unpicked items join these once the owner answers.
- **A dragged handle seeks on every pointer move** (`performance.md` 7): far seeks take about 300 ms on a hard clip; show the filmstrip's frame while dragging. M, a taste round.
- **Small window things** (`ui.md` 13, 17). Fixed on 2026-12-09, with specs: `ui.md` 10 (the dock shows the count and bar, no second percentage), 14 (the download error ends at its cause) and 15 (the `<aside>` is named, and the profiles form a radio group). Left, because each needs a design choice:
  - no help entry on the main screen: where the link goes (the empty state or the title bar) is a taste call;
  - the size picker covering the left handle: it needs a new placement.

  S each.
- **Cut as the primary action while the result's handles are moved** (`ui.md` 11). Settled: text links for actions. S.
- **Undo for Remove, Clear finished and deleting a profile** (`ui.md` 16). M.
- **Editing beyond one trim** (`features.md` 3–5): already in plan 6's 6.4 and 6.5 above. The finding adds evidence from Medal and Discord's clip editor.
- **Paste to add** (`features.md` 6): now P7-T3.
- **Steam's recordings** (`features.md` 8). Settled: no Steam watch. Say "export first" in the guide if asked. S.
- **A spoiler toggle** (`features.md` 11), if the Discord sitting confirms the `SPOILER_` prefix. S. The finding's other small things (GIF, the Windows 11 verb, Send to) are in plan 6 above.

**From the Phase 2 audit** (P2-T9, 2026-12-09; [`docs/critique/audit-phase-2.md`](critique/audit-phase-2.md)). Its P2 findings (1–3) and its radii (4) are proposed as two fix tasks; if one isn't taken, its findings come back here. These are its other P3s:
- **The empty bracket animates its width on drag-over** (audit 5) → #5.

**From the December research** (2026-12-21; read in the code, not reproduced; Phase 6 took the rest):
- **The shipped profile "Smallest (AV1)" saves MKV:** now P8-T3.
- **The window stays blank while FFmpeg is slow to answer:** `bootstrap` waits up to 10 seconds for `ffmpeg -version`. Return the settings first and check FFmpeg after. S to M.
- **An encoder that hangs is never noticed:** an encode has no time limit; Cancel works. M. FFmpeg 9.0.2 itself hung on a trim of one odd fragmented MP4 made for a test (P8-T2, tried outside the app).
- **NVENC's quality features are off** (lookahead, adaptive quantisation, multipass). Needs a quality measure (SSIM or VMAF) that `perf` doesn't have, and the first aims measured again. M.
- **200 filmstrips take about two minutes,** two at a time (`pick.md` 16, never moved here). S.
- **The watch never tries again after a passing failure,** such as a full disk. S to M.

**From Phase 6** (2026-12-21):
- **Lite still grows a clip that already fits** (P6-T3): its planner can cap since P6-T9 (`encoder` in `planner.ts`), but Lite names no encoder, because a browser's isn't in the catalog and how much headroom it needs isn't measured. S to M.
- **FFmpeg outlives a killed Sub20** (P6-T4): after a crash its encode runs on until it finishes, and the unfinished file goes only at a later start. A Windows job object that closes with the app would stop both. M.
- **The number fields in Options take no comma** (P6-T6): `number` in `OptionsSheet.svelte`. Check-free. S.

**From the critique before 1.0** (2026-12-22; [`docs/critique/before-1.0.md`](critique/before-1.0.md)):
- **A clip wider than 4096 pixels always falls to the CPU** when its size is kept (finding 10, reproduced: 5120×1440 at 20 MB, "Width 5120 exceeds 4096" from `h264_nvenc`). The result is right, only slower. Plan within the encoder's limit, as Lite does (`plan_within`), once it is known which cards have which limit. S to M.
- **An encoder list that didn't load is remembered as "nothing works"** (December research, 16; read, no trigger found): `built_in` in `hardware.rs` returns an empty list on a timeout. Don't remember an empty one. Check-free. S.
- **WebView2 keeps its memory while minimised** (December research, 17): try its low-memory hint with `scripts/perf/window.mjs`; about 474 MB is the figure to beat. S to M.

**From the site's design round** (P4-T8, 2026-12-23):
- **The site has no 404 page:** a wrong address shows GitHub's own. A small `src/pages/404.astro` in the site's frame, with the way home and to the guides; check it under `/Sub20`. Check-free. S.
- **The write-up has no way back to the guides,** and neither it nor `/download/` is marked in the nav. S.
- **The kit's CSS and scripts ship as written** (Lighthouse: unminified, and they block the first paint). `site/public/assets` is never edited, so a step after the build would minify the copies in `dist`. S.
- **Empty ground the owner may want back,** each in a settled layout: on a 1440 Mac, 315px under the story in `#lite` (a full screen; `#download` was let off that in November); on a 768×1024 tablet, about 190px over and under the hero, whose window is drawn at 0.42 (the phone's picture would fill it). Owner's call. S each.
- **The site's app pictures have no script in the repo.** P4-T8 retook seven with a throwaway one on `e2e/harness.mts`. A picture taken before the app's font has loaded comes out in Segoe UI, as six had, so wait for `document.fonts`. `phone.webp` is the mock at 375×812 with the History button taken out of the page, because the mock can't pose as Lite. Put the script in `scripts/`, and a `?flag` for Lite's capabilities on the mock. Check-free. S.
- **On a phone the clip strip cuts a long name to "… ke3.mov",** seen in that picture: `ClipRail.svelte` leaves the name 56px. S, a taste call.
- **In a phone-narrow window on a Windows computer** the hero's installer note runs to two lines and its second lies over the window's faded top. S.

**From Phase 8** (2026-12-22):
- **An MKV whose clock begins late is cut late** (suspected in P5-T2, reproduced 2026-12-23): one whose first picture and sound are at 1.4 s, trimmed from 4 s, begins at what the player shows at 5.4 s. FFmpeg counts `-ss` from the file's first packet, the player from the file's 0, and the length shown is 1.4 s too long. Recorders begin at 0; a stream copy that keeps its times doesn't. An MP4 with the same offset counts right in FFmpeg; how the player shows one isn't checked. S.
- **A near miss is taken for the encoder's floor** (0.9.8's check on the graphics card): `when_over` steps down or goes to the CPU when a retry shrinks the file by under 5%, but after a miss of 1 to 5% the retry only asks for 3 to 7% less. 4 of 36 trims of a generated clip lost 1080p that way, or went to libx264; none of 42 trims of the owner's recordings did. Tried: also ask that the file is still over 5% too big; the unit tests pass, and 1080p is kept in 3 of the 5 cases tried (the other two miss again and end at 720p). Asking for more after a retry that didn't move may settle those. The write-up and `show-hn.md` state the 5% rule. S. Figures: `record.md`, "Short trims on `h264_nvenc`".
- **`h264_nvenc` misses on short trims:** its first try was over in 19 of 42, against 5 of 26 whole clips, and each miss is a second encode. `plan::first_aim` gives it no margin; measure one on trims. S.
- **A whole `.ts` with a still of over 10 s loses its picture after it** (P8-T5, 2026-12-23, made for a test, FFmpeg 9.0.2: 152 of 600 frames for a still of 40 s). FFmpeg takes the still for a fault in the clock (`-dts_delta_threshold`, 10 s). Trimmed, the same clip is right. A real recording like it hasn't been seen. S to M.
- **A trim across a clock that starts again isn't noticed** (P8-T5, by its review): in a `.ts` of two recordings joined end to end, a trim up to the end of the first can carry the second's sound after it, and one across the join skips part of the second. FFprobe gives such a file the length its clock says, so the window shows it short too. A `shortcut:` in `command::seek`. M.
- **A trim that begins inside a still shows nothing until the next picture** (P8-T5; FFmpeg 9.0.2, an MP4 and a `.ts`): trimmed 7 s before the end of a 40 s still, the result had no picture for its first 7 s, and with Replace the original goes, because P8-T2 compares only where tracks end. M.
