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
- **The shipped profile "Smallest (AV1)" saves MKV:** now P8-T3.
- **The window stays blank while FFmpeg is slow to answer:** `bootstrap` waits up to 10 seconds for `ffmpeg -version`. Return the settings first and check FFmpeg after. S to M.
- **An encoder that hangs is never noticed:** an encode has no time limit; Cancel works. M.
- **NVENC's quality features are off** (lookahead, adaptive quantisation, multipass). Needs a quality measure (SSIM or VMAF) that `perf` doesn't have, and the first aims measured again. M.
- **200 filmstrips take about two minutes,** two at a time (`pick.md` 16, never moved here). S.
- **The watch never tries again after a passing failure,** such as a full disk. S to M.

**From Phase 6** (2026-12-21):
- **Lite still grows a clip that already fits** (P6-T3): its planner can cap since P6-T9 (`encoder` in `planner.ts`), but Lite names no encoder, because a browser's isn't in the catalog and how much headroom it needs isn't measured. S to M.
- **The changelog page has two `h1`s** (P6-T7). Check-free. S.
- **Lite can hold the same size twice, and keeps the old size list:** now P5-T1.
- **FFmpeg outlives a killed Sub20** (P6-T4): after a crash its encode runs on until it finishes, and the unfinished file goes only at a later start. A Windows job object that closes with the app would stop both. M.
- **The number fields in Options take no comma** (P6-T6): `number` in `OptionsSheet.svelte`. Check-free. S.
- **A picture that stops while the sound goes on isn't noticed** (P6-T5): reproduced on 2026-12-22, now P8-T2.
- **Lite shows the History button:** now P5-T1.

**From the critique before 1.0** (2026-12-22; [`docs/critique/before-1.0.md`](critique/before-1.0.md)):
- **A clip wider than 4096 pixels always falls to the CPU** when its size is kept (finding 10, reproduced: 5120×1440 at 20 MB, "Width 5120 exceeds 4096" from `h264_nvenc`). The result is right, only slower. Plan within the encoder's limit, as Lite does (`plan_within`), once it is known which cards have which limit. S to M.
- **`npm run e2e` fails on an old `plan.wasm` without saying why** (finding 11). Have `e2e/planner.spec.mts` compare its date with `plan.rs`'s and name `node scripts/build-plan-wasm.mjs`. Check-free. S.
- **An encoder list that didn't load is remembered as "nothing works"** (December research, 16; read, no trigger found): `built_in` in `hardware.rs` returns an empty list on a timeout. Don't remember an empty one. Check-free. S.
- **WebView2 keeps its memory while minimised** (December research, 17): try its low-memory hint with `scripts/perf/window.mjs`; about 474 MB is the figure to beat. S to M.

**From Phase 8** (2026-12-22):
- **A local `check` can pass on another worktree's code** (reported by P8-T1, whose encode test ran from a binary without it; not reproduced again): worktrees share one cargo folder and cargo's hash ignores the workspace path, so an artifact another worktree built can count as fresh. The lock in `scripts/cargo.mjs` only stops them running at once. CI is not affected. Until it is fixed, give a worktree its own `CARGO_TARGET_DIR` when two sessions build at once. Give each worktree a folder of its own, or make the wrapper rebuild the workspace's crates when the worktree changed. Check-free. S to M.
- **One sound track with a hole plays early in Lite** (P8-T1): what follows a 3 s hole comes 3 s early, through Mediabunny's own path. The app is right. Sending such a clip through `mix` would fix it; it fits P5-T2, whose spec can test it. S to M.
- **A trimmed MPEG-TS clip in Lite begins with a moment of nothing** (P8-T1): the trim counts from the file's own clock (1.4 s in the test clip), so a result opened with 0.4 s of nothing. It was so before. S.
