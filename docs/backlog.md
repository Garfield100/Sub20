# Backlog

Work found along the way that no phase holds yet: audit findings past a phase's three fix tasks, flaky tests, ideas. Each entry: **a bold title** (source, date), then what and why in a few lines. The next phase's planning reads this; check-free entries are what idle workers and nightly `/goal` runs take. Delete an entry in the commit that does it.

**Unpicked from the Phase 1 pick list** (P1-T6, owner, 2026-12-09; numbers are `docs/critique/pick.md`'s).
- **18. No notice when a manual batch finishes** (`features.md` 7): now P7-T2.
- **19. The plan row and dock wrap badly at 900×620** (`ui.md` 9, 12). S. The plan row (9) → #3.
- **21. Write the as-built design differences into CLAUDE.md** (`ui.md`, "as built"): documentation only; the owner's call on each.

**The address on a subdomain** (plan 5's 5.4, set aside again by the owner, 2026-12-09): `sub20.amjad.sh` in place of `y4dd.github.io/Sub20`. Moving restarts search indexing.

**Plan 6, after 1.0** (archived `docs/plans/6-after-1.0.md`, 2026-12-08). Read there for detail; each becomes a task only when a phase takes it.
- **Package managers** (6.1): winget is P7-T4. Scoop, Flathub, AUR, one at a time.
- **Smaller things asked for or left over** (6.4).
- **New features** (6.5), with **words in one place** (3.7: the window's strings in one module, ready for translation; no behaviour change).
- **Lite: VP9, and cutting a result** (CLAUDE.md, "Not in Lite yet").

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
- **The shipped profile "Smallest (AV1)" saves MKV,** which Discord may not play. Paste one MKV into Discord first. If it doesn't play, make the profile MP4 with AAC, with a small migration for the untouched old one. S to M.
- **The window stays blank while FFmpeg is slow to answer:** `bootstrap` waits up to 10 seconds for `ffmpeg -version`. Return the settings first and check FFmpeg after. S to M.
- **An encoder that hangs is never noticed:** an encode has no time limit; Cancel works. M.
- **NVENC's quality features are off** (lookahead, adaptive quantisation, multipass). Needs a quality measure (SSIM or VMAF) that `perf` doesn't have, and the first aims measured again. M.
- **200 filmstrips take about two minutes,** two at a time (`pick.md` 16, never moved here). S.
- **The watch never tries again after a passing failure,** such as a full disk. S to M.

**From Phase 6** (2026-12-21):
- **Lite still grows a clip that already fits** (P6-T3): its planner can cap since P6-T9 (`encoder` in `planner.ts`), but Lite names no encoder, because a browser's isn't in the catalog and how much headroom it needs isn't measured. S to M.
- **The changelog page has two `h1`s** (P6-T7). Check-free. S.
- **Lite can hold the same size twice** (`loadSettings` in `web/backend.ts`), added in Settings before P6-T6: the size picker and Settings then fail to draw. Drop repeats when the settings load, as `tidy()` does. Check-free. S.
- **Lite keeps the old size list** (P6-T8): `loadSettings` in `web/backend.ts` has no `tidy()`, so a returning visitor still sees 500 MB and not 100 MB. Move an old default list on, with the entry above. Check-free. S.
- **FFmpeg outlives a killed Sub20** (P6-T4): after a crash its encode runs on until it finishes, and the unfinished file goes only at a later start. A Windows job object that closes with the app would stop both. M.
- **The number fields in Options take no comma** (P6-T6): `number` in `OptionsSheet.svelte`. Check-free. S.
- **A picture that stops while the sound goes on isn't noticed** (P6-T5): a result counts as short by its longest track, so Replace and the watch's "Delete them" still put that original in the bin. "Never lose a file" makes it worth a task: compare the picture's length with the source's, track by track, which also ends the false "ends early" on a muted clip whose sound ran on. M.
- **Lite shows the History button** (seen live, 0.9.7): its `can.history` is false, but nothing in the window reads the flag (`TitleBar.svelte`), and CLAUDE.md says History is hidden there. S.
