# Phase 3: Reliability and the beta's close

**Status:** see `PLAN.md`. **Depends on:** Phase 2. **Read first:** `CLAUDE.md`, [`../plans/3-desktop-beta.md`](../plans/3-desktop-beta.md), [`../plans/7-tray.md`](../plans/7-tray.md)

## Goal
Never over the limit, never a lost file, on the machines people have: close the open work of plans 3 and 7. Serves priority 2.

## In scope
Outline; briefs written when the phase starts, from the archived plans' open tasks and what Phases 0–2 left:
- Real clips through the engine (3.2): OBS, Game Bar, Steam, Medal, iPhone HDR, Android VFR, with files the owner gives.
- A long recording (3.3): memory, the estimate, Page Up/Down.
- The notice click in a release build (3.4) and the AppImage update on Arch (3.5), each in a sitting of its own within the 30-minute budget (plan 7's checks are P0-T8).
- The beta's reports fixed (3.6), each first as an automated test. The testers themselves start now (PLAN.md, "The owner, now"), so a week of use is behind them by this phase. Reports are GitHub issues; the archived plan 3's 3.6 list stays the record of earlier ones.
- Anything automatable from plan 3's "By hand" list moved into specs.
- Code signing (3.8): wire SignPath in if granted.

## Out of scope
New features; launch copy.

---

## Tasks

**Order:**
- **Wave 1:** T1, T4 and T5. T4 changes `src-tauri/src/lib.rs` and T5 changes `App.svelte`, so no two of them share a `hot_spots` file.
- **Wave 2:** T2, T3 and T8. T8's wiring needs nothing from SignPath, but its last step does.
- **Wave 3:** T6 once T4 has landed (both may touch `lib.rs`), then T7 as reports come in. T7 also stands open through the phase.
- **Shared files:** T2 and T3 both add to `crates/core/tests/e2e.rs` and `docs/plans/record.md`, which are not hot spots; whichever lands second rebases. Only T7 edits `CHANGELOG.md` beyond its own line.
- **Check budget:** about 24 of 30 minutes.
  - **One hardware sitting (T6):** about 15 minutes. Its Windows half is the release test copy; its Arch half is the owner's machine.
  - **One Discord sitting (T2):** about 6 minutes.
  - **One taste step (T2):** about 3 minutes.
- **Sources:**
  - the In scope list above;
  - plan 3's open 3.2–3.6 and 3.8, and its "By hand" list;
  - plan 7, which is closed: its last line, the update from the tray, moved to Phase 4;
  - `docs/backlog.md`'s reliability items;
  - GitHub issues: none open or closed on 2026-12-09.

### P3-T1: Two results finishing at once never take one name [done 2026-12-09]
**Depends on:** none. **Model:** Opus.

The backlog's line from P2-T1's review. `output::free_name` checks `exists()`, then `place` renames over whatever is there, with nothing held between the two. Two jobs finishing together can pick one name and the second replaces the first. For example, `clip.mp4` and `clip.mkv` at one size both become `clip-20mb.mp4` in one folder, which loses a result.

Hold one lock across the choice and the rename, in `place` and in `rename`: a `static Mutex`, since one process does all the placing. Write a test that races two `place` calls on one stem through a barrier, and fails without the lock. Delete the backlog line in the same commit.

**Acceptance.** Automated: the race test, many rounds, on both CI systems. Manual: none.

**Built:**
- **The lock:** `output::NAMING`, a `static Mutex`, is held in `place` from `free_name` until the partial file has taken the name, and again around the last rename to the original's name when replacing.
  - It is released while the original goes to the bin, which can take a while, so other jobs aren't held up.
  - `rename` holds it from its `exists()` check to the rename.
  - A poisoned lock is taken anyway: it guards no data.
- **`shortcut:`** it guards this process only. Another program writing that name in the same instant still loses to the rename; a no-replace rename (`renameat2`, `MoveFileEx` without `REPLACE_EXISTING`) is the upgrade if that is ever seen.
- **The test:** `results_finishing_at_once_never_take_one_name` places eight partial files on one stem at once through a barrier, for 50 rounds. It checks for eight names and that every file's contents were kept.
  - Without the lock it failed 3 runs of 3 on the first round here; with it, it passes.
- **The backlog line** is deleted. The review found the same race in `watch::put_away` moving originals into `processed/`, outside this brief; it is a new backlog line.

### P3-T2: Real clips: the kinds the engine hasn't seen [done 2026-12-09]
**Depends on:** none. **Model:** Opus.

Plan 3's 3.2. **Needs the owner:** recordings they or friends give:
- an OBS MKV with the microphone on its own track;
- Xbox Game Bar;
- a Steam export;
- Medal;
- an iPhone video (HEVC, HDR, rotated);
- an Android video (variable frame rate).

**Built before they arrive:**
- **Generated e2e cases** for the kinds no test covers yet:
  - a rotated clip (display matrix 90°): the result is upright with its sides the right way round;
  - a variable-frame-rate clip: it lands under the limit, and sound and picture end together;
  - a 10-bit HLG HEVC clip that is also rotated.
- **A script** that runs `cargo run -p sub20-core --example compress` over a folder and prints one `record.md` row per file:
  - kind and length;
  - size against the limit;
  - encoder and attempts;
  - HDR, sound tracks, rotation and frame-rate mode.

**When the files arrive:**
- Run the script and record each kind in `record.md`.
- Each failure becomes a generated test first, then a fix.
- Any kind the owner can't get stays "unverified" in the record.

**Acceptance.**
- **Automated:** the generated cases on both CI systems; the script's output in `record.md` for every kind given.
- **Manual, Discord sitting, must-pass, about 6 minutes:**
  - the iPhone and Android results pasted into Discord play on the desktop and on a phone;
  - an MP4 cut result plays from its cut start on a phone (CLAUDE.md, "Loose ends").
- **Manual, taste, about 3 minutes:** the iPhone HDR result's colour against its source, by eye.

**Built (before the files):** the owner's clips haven't come, so their rows in `record.md` and the Discord sitting wait in `docs/manual-tests/P3-T2.md`.
- **Three generated cases** in `crates/core/tests/e2e.rs`:
  - **A clip turned by a display matrix**, scaled to a 480 short side, since a real phone clip nearly always is. It comes out portrait, with no matrix left, and a white block stays in the same quarter of the picture.
  - **A variable-frame-rate clip** (60 fps, then two frames in three, then one in four). It fits; its picture lasts as long as the source's, its sound ends with it, and a white frame at 5 s stays at 5 s. An evenly spread frame rate would move that frame to about 6.7 s, which the lengths alone can't catch.
  - **A turned 10-bit HLG HEVC `.mov`**: read as HLG, tagged BT.709 and upright.
  They pass here with FFmpeg 9.0; the engine needed no change.
- **`scripts/record-clips.mts FOLDER [--mb 20] [--out DIR]`** runs the compress example's new `--json` mode over a folder and prints a `record.md` row per file: codec, size, frame rate and its mode, length, HDR, sound tracks, rotation, the result against the limit, encoder and attempts. Results go to a temp folder, never the clips' own. A crash still prints the rows already done.
  - The frame-rate mode compares FFprobe's base and average rates (`shortcut:` noted in the script); unknown is "?", never "variable".
  - Its formatting has unit tests, and it was run on generated clips of each kind.
- **Manual step 3** (an MP4 cut on a phone) uses a generated clip with the time drawn on it, so it needs none of the owner's clips and can go in the next Discord sitting on its own.

**Result (owner, 2026-12-09):** `P3-T2 passes`. Step 3, the MP4 cut on the phone, passed, so Discord's phone app honours the edit list (CLAUDE.md's loose end closed). The owner gave no clip files to the agent, so `record-clips` has no real rows in `record.md`; OBS, Game Bar, Steam, Medal, iPhone and Android stay "unverified" there until files come.

### P3-T3: A long recording: memory, the estimate, Page Up and Page Down [done 2026-12-09]
**Depends on:** none. **Model:** Opus.

Plan 3's 3.3, measured by an agent instead of in the owner's sitting.
- **Memory and time:**
  - generate an hour-long 1080p60 file with two sound tracks with the machine's own FFmpeg;
  - in a release test copy with its own identifier, measure Sub20's and WebView2's memory while it loads, while its filmstrip fills, and through a compress;
  - time the compress against the window's estimate.
- **Page Up and Page Down:** a spec on the mock's 30-minute demo clip checks that each moves a handle by a page and stops at the other handle and at the ends. No mock change is needed.
- **If a number grows without bound or the estimate is off by more than a third:** reproduce it as a test, then fix it.

**Needs the owner:** nothing. Their own hour-long file is welcome but not waited for.

**Acceptance.**
- **Automated:** the Page Up and Page Down spec.
- **Measured:** memory at each stage and the estimate against the real time, in `record.md`.
- **Manual:** none.

**Built:**
- **The spec** (`flows.spec.mts`, "keyboard only") chooses a folder on the mock, which adds all four demo clips, the 30-minute recording among them, so no mock change was needed. It checks:
  - a page is a twentieth (92 s);
  - Page Up and Page Down stop at the video's ends.
- **The spec found a fault, now fixed.** A handle pushed into the other walked both along: `setTrim` kept half a second (`MIN_KEEP`) by moving the end, so each further press moved the start and the end on by 0.5 s.
  - `setTrim` now keeps the handle that didn't move where it is, and the moving one stops half a second short of it.
  - The same path served the arrow keys, `[` and `]`, the time fields and dragging.
  - **The cut view had the same walk, now fixed.** `setCut` follows the same rule, and "the result and Cut" checks it with the start off zero. Its check failed on the old code.
  - The spec pins both stops, and it failed on the old code (start 927.5 s against an end at 920).
- **Measured** (`record.md`, "An hour-long recording"), on a generated hour of 1080p60 with two sound tracks, compressed to 500 MB in a release test copy, twice:
  - nothing grew;
  - WebView2 at about 470 to 530 MB throughout, and Sub20 at 8 MB;
  - FFmpeg at about 620 MB at peak while encoding;
  - the time left within a third at every mark, and within a few seconds from halfway on.

  No fix was needed.
- **`scripts/perf/window.mjs`** gains `--only long` and `--mb`. Each wait has a deadline, so a failed or refused compress throws instead of polling forever, and the test copy is closed on every exit, so the run can be repeated on a real recording.

### P3-T4: Plan 3's "By hand", shell half, as tests [done 2026-12-09]
**Depends on:** none. **Model:** Opus.

The lines of plan 3's "By hand" list that the simulated input can check:
- **The crash log:** a panic through `log_crashes` appends to `crash.log` and restarts it past 256 KB. `diagnostics::report` includes the log's end. CLAUDE.md says the crash log has only been built and type-checked.
- **The quit question:**
  - draw the decision out of `may_quit` as a pure function of the jobs: manual, watched, queued or running, and the tray;
  - test it as a table.
  - The native dialog stays untested.
- **Copy diagnostics on Linux:** `diagnostics::report`'s test runs on Ubuntu CI. It checks that the home folder is written as `~` and that FFmpeg and the encoders are named.
- **Explorer's batch:** `videos_opened_together_arrive_once_each_in_name_order` covers the order. Add the gathering, where launches within `OPENED_QUIET` become one batch, if it isn't covered.

Tick these lines in the record as checked by test, not by hand.

**Acceptance.** Automated: the tests, on both CI systems. Manual: none.

**Built:** three decisions came out of `src-tauri/src/lib.rs` as plain functions, each with tests.
- **`quit_question`:** whether quitting asks, and what, from the jobs queued or running, the user's among them, a close into the tray and "Stop and quit" already said. `may_quit` calls it and keeps the dialog and its one-at-a-time guard. It is tested as a table.
- **`append_crash`:** the crash log's write, starting over past `CRASH_LOG_MOST` (256 KB). One test covers the write directly. Another installs `log_crashes`, panics in a named thread, checks the file and `diagnostics::tail_of`, then puts the default hook back.
- **`settled`:** the wait until no video has joined for `OPENED_QUIET`, handing back the list still locked. It is tested with launches spread over more than one quiet time, and one that comes late.

In the core, a report test with Linux paths reads its crash log's end through `tail_of`, the way the shell does. It checks `~` for the home folder, FFmpeg and the encoders named, and only the log's last lines included.

Plan 3's record ticks "Quit, diagnostics, crash" as checked by test, and adds the batch to "Opening videos from the system", which stays open for Linux. Still untried: the native dialog, and the copy to the clipboard on Linux.

### P3-T5: Plan 3's "By hand", window half: a screen reader's path as specs [done 2026-12-09]
**Depends on:** none. **Model:** Opus.

Use `impeccable` (`harden`). The screen-reader line, as far as specs reach:
- **Sheets:**
  - every sheet traps Tab, closes on Escape and gives focus back to its opener (today only the keys sheet has a spec);
  - the window behind an open sheet is `inert`. This is backlog audit 7: `aria-modal` alone is unverified in WebKitGTK.
- **Keyboard:** the size picker and every `Segmented` work by keyboard alone.
- **axe:** runs on each sheet open, in both schemes.

**Acceptance.** Automated: the specs. Manual: none; NVDA itself is an open question below.

**Built:**
- **Behind a sheet the window is `inert`.** That covers `main` and the pile question, so a screen reader's cursor can't leave the dialog where `aria-modal` isn't honoured. This was backlog audit 7; its line is deleted.
  - The notices stay live, so they are still announced; their Dismiss button can still be reached by a screen reader's cursor (not by Tab).
  - `shortcut:` a sheet that replaces another (a notice opening History over Settings) gives focus to the page on close, as before; remember the first opener if anyone meets it.
  - Whether WebKitGTK honours `inert` is untested here. Only Chromium ran the specs.
- **The specs found three faults in `Sheet.svelte`, now fixed:**
  - **Focus didn't come back once the window was inert:** the sheet gave it back while the window was still inert. It now gives it back on a microtask, after the update.
  - **Tab left Options at More:** the trap's list of stops lacked `<summary>`. It also counted the radios a `Segmented` keeps at `tabindex=-1`, and the fields inside the closed "More" (a closed `<details>` keeps boxes for what it hides). So it took the wrong control for the last stop. It now keeps only stops with a tab index of 0 or more, outside a closed `<details>`.
  - **A size chosen by keyboard dropped focus to the page:** the button or field chosen with closes with the picker. `setSize` now gives focus back to the size (`Dock.svelte`).
- **The specs** are in `flows.spec.mts`, under "a screen reader's path":
  - **Each sheet** (Settings, History, Options, Keyboard), opened from the keyboard: Tab and Shift+Tab stay inside for every stop plus two, the window is inert while it is open and live after, and Escape gives focus back to the opener.
  - **The size picker** by keyboard alone: a typed size, a preset, Escape and tabbing out. Each one closes the picker with focus back on the size.
  - **Every `Segmented`** in Options (with More open) and Settings: an arrow moves the choice and focus with it, the opposite arrow brings it back, and the group keeps one tab stop.
- **axe** already ran on each sheet in both schemes (`a11y.spec.mts`), so nothing was added there.

### P3-T6: The hardware sitting: a release copy on Windows, the AppImage on Arch [done 2026-12-21, Arch half skipped]
**Depends on:** T4. **Model:** Opus.

Plan 3's 3.4 and 3.5, and the Linux line of "By hand", cut to what only hardware can show.

**Built first:**
- Any part of the Arch list that a test can check goes into one, if it isn't covered already: the loopback server refuses an unregistered file and a wrong token (`ranges` covers ranges), and an AppImage asks for its own update key.
- Then prepare the Windows half: a release test copy with its own identifier, built and launched by the agent, with the exe under a `\target\debug` folder so notices show.

**The script** has at most six must-pass steps. **Windows half:**
1. A watch notice clicked while on screen opens its clip on the bench (3.4).
2. A cut result that keeps its name plays the cut file in the window, not the uncut one from cache (CLAUDE.md, "Loose ends").

**Arch half (AppImage, NVIDIA):**
3. 0.9.3 updates itself to the latest and comes back as an AppImage (3.5). No new release is needed.
4. Copy then paste into Discord, and drag-out.
5. The preview plays, and Copy diagnostics names NVENC.
6. Opening a video from the file manager works, and the window isn't blank. If it is, say whether `WEBKIT_DISABLE_DMABUF_RENDERER=1` fixes it.

**Needs the owner:** the Arch machine. The Windows half needs only clicks.

**Acceptance.**
- **Automated:** the new shell tests.
- **Manual:** the script, about 15 minutes.
- **Blocks:** T6 itself only. A failure in step 6 becomes a task that sets the variable at start.

**Result:** the Windows half passed (owner, 2026-12-09). The Arch half was skipped (owner, 2026-12-21) and its script deleted: Sub20 says Linux is untested instead (P6-T7). Steps 3 to 6 are in git history if a Linux tester comes along.

**Built:** the sitting waited in `docs/manual-tests/P3-T6.md`, its six steps as the brief lists them.
- **Tests:** the media server's test already refused a wrong token, an unknown id, a path out of its folder and a file's path outside the token, so nothing was added there. The update key's AppImage case is new: the choice of package came out of `update_target` as `package_part`, with a test that only a deb or an rpm adds a package part, so an AppImage asks for the plain `linux-x86_64` key, which `collect-release`'s test already gives the AppImage.
- **The Windows copy is not built yet** (the brief's "Built first" said to): the Main Agent asks for it when the owner sits down. The script lists how the agent builds it through the shared target, copies it under a `target/debug` folder for notices, and turns its update check off, so no release can install over the real Sub20.
- **Arch:** 0.9.3 runs under the real identifier and would write over newer settings and watch memory, so the setup has the owner put any newer data folder aside first. A blank window is checked at the first launch, with `WEBKIT_DISABLE_DMABUF_RENDERER=1` as the retry, so steps 3 to 5 aren't lost to it.
- **Step 6 on an AppImage:** an AppImage registers no file types by itself, so the step picks it under Open With. `opened_paths` drops an argument that isn't a path on disk, so a file manager that passes a `file://` address would open an empty bench; the step's failure names that.

### P3-T7: The beta's reports, and the testers' sheet after Phase 2 [built 2026-12-09, open for reports]
**Depends on:** none. **Model:** Opus.

Plan 3's 3.6.

**Needs testers' reports.** There are no GitHub issues on 2026-12-09.

**Built before they come:** `docs/testing.md` is read against the window after Phase 2 and changed where a step or label no longer matches. The changes to check:
- the clip list's checkboxes and single tab stop;
- the broken-FFmpeg screen;
- the status line;
- the AMD folder;
- the tier names.

**As reports come:**
- Each report becomes a GitHub issue.
- A bug that loses a file, saves over the limit or crashes is fixed first, as a test first.
- Fixes go out as 0.9.x when the owner tags one.
- Feature requests go to `docs/backlog.md`.

**Closes:** on 10 January 2027, with the reports so far (owner, 2026-12-21). Any open by then are listed for Phase 4.

**Acceptance.**
- **Automated:** each fix's test.
- **Manual:** none. A fix that only hardware can show joins T6's sitting, or the next phase's if T6's has passed.

**Built:**
- **Reports:** none so far. There were no GitHub issues, open or closed, on 2026-12-09. The task stays open for them until the phase ends.
- **`docs/testing.md`, read against the window after Phase 2.** Every label it quotes is still the window's, checked in the source, so the existing steps stand. Added:
  - **Part 2, step 1:** each row's box, the "3 of 3 to compress" line, and a long name cut in the middle (P2-T3).
  - **Part 2, step 3:** the size named **Free** (P2-T5), and Ctrl+Enter on the button (P2-T7).
  - **Part 2, step 10:** an unticked clip left out, with **Compress 2 of 3 videos**.
  - **Part 2, step 12, new:** a size too small for a clip says why, how long a clip it holds and the fix, and the list counts it as too long (P2-T3).
  - **Part 3, step 5, new:** light mode keeps the focus outline and the yellow progress visible (P2-T6, P2-T11).
  - **Part 7:** the list as one Tab stop and Compress a few Tabs on (P2-T7); the window behind a sheet out of reach (P3-T5); a plan read once a handle rests, and a compress heard as its changes of state, not its percent (P2-T10).
  - **Part 8:** the FFmpeg download, cut off halfway, stops about 30 seconds later, says nothing arrived, and offers **Try again** (P2-T4).
- **Left as it was:** the AMD folder (part 4) was already in the sheet, from P2-T5. The broken-FFmpeg screen isn't something a tester can bring about, so it isn't a step.

### P3-T8: Sign the Windows installer [built 2026-12-09, waiting on SignPath]
**Depends on:** none. **Model:** Opus.

Plan 3's 3.8. **Needs SignPath's answer.** The policy page (`site/src/pages/code-signing/`) exists.

**Built before the answer:**
- **Wiring in `release.yml`:**
  - signing of `sub20.exe` and both NSIS installers, through SignPath's action;
  - run only when its secrets are present, with a log line saying it was skipped otherwise;
  - Authenticode before the updater's `.sig`, through `bundle.windows.signCommand` or by signing again after.
- **A script test** checks that order in the workflow, so a later edit can't put the `.sig` first.

**After it is granted:**
- the required credit on the policy and download pages;
- the SmartScreen steps in the README, the site and `docs/testing.md` changed to what a signed installer shows.

A release tag stays the owner's.

**Acceptance.**
- **Automated:** the order test; a run of `release.yml` by hand that builds without the secrets and skips signing.
- **After the grant:** the owner tags a 0.9.x. Its installer shows SignPath Foundation as publisher, and a 0.9.x install updates to it. This is a step in Phase 4's release sitting.
- **Manual:** none in this phase.

**Built** (the wiring, switched off; the credit and the SmartScreen text wait for the grant):
- **How it signs:** `release.yml`'s Windows job signs through SignPath's own action (`signpath/github-action-submit-signing-request`, v3.2), which signs a GitHub Actions artifact. A request can't be made from inside Tauri's bundler, so `bundle.windows.signCommand` was not used. The order:
  1. Compile.
  2. Stamp `sub20.exe` as the NSIS build's.
  3. Sign it and put it back.
  4. Package the download without FFmpeg, and set its bundle folder aside as `bundle-lean`.
  5. Package the download with FFmpeg.
  6. Sign both installers in one request.
  7. Make each updater `.sig` again from the signed installer: `tauri signer sign --app-version`, because Tauri 2.12 binds the version into the signature's trusted comment, as `tauri bundle` does.
  8. Collect.
- **Why the stamp (the review's catch):**
  - `tauri bundle` writes the package type into the program (`patch_binary`: `__TAURI_BUNDLE_TYPE_VAR_UNK` becomes `…_NSS`) before packing it, which would break a signature made before.
  - So the step writes the same stamp before signing. The bundler then finds no marker, warns, and leaves the bytes alone. The program reads `bundle_type()` as NSIS, as today's releases do.
  - This was tried on a copy of a local build: one marker, stamped, and a second run refuses.
  - `--no-binary-patching` was the other way. It would leave `bundle_type()` unset on Windows, which Sub20 doesn't read there, but the stamp keeps the program as it is.
- **Two approvals per release** on SignPath, the program and then the installers. Each step waits up to an hour.
- **`collect-release.mjs collect`** takes `--bundle` for the folder set aside.
- **Switched off:** each signing step runs only on Windows with the `SIGNPATH_API_TOKEN` secret (the job's `SIGNING`). Without it a notice says the downloads aren't code-signed.
- **The token reaches only the two steps that sign.** It isn't in the job's env, where `npm ci`, every `build.rs` and the other actions would see it. The organisation, project and policy are the variables `SIGNPATH_ORGANIZATION_ID`, `SIGNPATH_PROJECT_SLUG` and `SIGNPATH_POLICY_SLUG`.
- **Pinned:** SignPath's action is pinned to a commit, since it is handed the API token.
- **The test:** `scripts/release-signing.test.mts` checks:
  - the step order;
  - that nothing is collected before the `.sig` is remade;
  - `--app-version`;
  - the Windows-and-token condition on every signing step;
  - that the token goes only to the steps that sign;
  - that the stamp comes before signing;
  - the pin.

  Moving the re-signing step before packaging, or dropping `--app-version`, fails it. `collect-release.test.mts` now collects the lean download through `--bundle`.
- **Checked by hand:** `signer sign` overwrites an existing `.sig`, and writes `version:` into its trusted comment. This was tried with a throwaway key in a scratch folder, never the updater key.
- **Unverified until the grant:**
  - **SignPath's artifact configuration.** The owner sets it up on SignPath: a zip whose `.exe` files are Authenticode-signed, returned with its folders as sent (`sub20.exe`, and `bundle-lean/nsis/…` and `bundle/nsis/…`).
  - **Whether its signature carries the product name and version** SignPath requires.
  - **One artifact configuration for two requests:** both requests use the project's default configuration (no `artifact-configuration-slug`), so it must fit both zips: `sub20.exe` at the root, and installers two folders down.
- **Also after the grant:** the release notes' line "Windows warns the first time you open Sub20, because it isn't code-signed yet" (`guide()` in `collect-release.mjs`) changes with the README and the site, or the first signed release says something false.
- **`shortcut:` left unsigned:** the NSIS uninstaller inside each installer and the FFmpeg sidecars in the full one. Sign them through `signCommand` with SignPath's API if SmartScreen or SignPath asks.

---

## Open questions
- **SignPath (3.8):** have they answered? Until then T8 builds the wiring with signing switched off.
- **Real clips (T2):** which of OBS, Game Bar, Steam, Medal, iPhone and Android can you get, and when? Each kind not given stays "unverified".
- **Two machines, one sitting:** can T6's Arch half be the same day as its Windows half, or should it be a second sitting? Either way it is about 15 minutes.
- **NVDA:** a screen-reader pass with NVDA isn't in `human_checks`, and specs only reach the markup (T5). Add it to the hardware sitting, or leave screen readers to what the specs check?
- **Testers:** is the beta post (`docs/launch/beta-post.md`, on your machine and not committed) posted, and has anyone started?
- **Intel and AMD:** with no tester on either, Quick Sync and AMF stay "unverified", and the CPU fallback covers them. Is that still fine for 1.0?
