# The routine afterwards: first issues, the roadmap, and what to watch

Drafted 2026-12-09 for P4-T4 (plan 5's 5.9 and 5.10). The owner's answers that day: issues answered within two days for the first month, a public GitHub Project, five `good first issue`s open at any time, and **no release cadence** (none is promised anywhere).

What is public and what isn't:
- `CONTRIBUTING.md` carries the promises (see "What to expect" there).
- The five issues below are opened with `gh` once their text is final. The commands are at the end.
- **The Project is not created.** It is a draft below, and waits for the owner's word.

## The five first issues

Each is small, needs no special hardware, and is self-contained. Labels: `good first issue`. The text is what goes in the issue; the first line is its title.

### 1. Add tests for the time helpers in `src/lib/format.ts`

```
**Where:** `src/lib/format.ts` (`clock`, `parseClock`, `span`, `remaining`) and `src/lib/format.test.ts`.

Only `nameParts` and the Discord tiers have tests in that file today. The time helpers are pure functions with examples already in their doc comments, so they are a good place to start:

- `clock(83.46)` is "1:23.5", `clock(3725)` is "1:02:05.0", and `clock(seconds, false)` leaves the tenths off.
- `parseClock` takes "90", "1:30" and "0:01:30.5" (all seconds), and returns `null` for anything else.
- `span` says a length in words: "26.8 s", "1 min 12 s", "1 h 4 min".
- `remaining` rounds time left the way a person would say it.

**What to do:** add `describe`/`it` blocks for these four, in the style of the tests already in the file, covering the examples above and the edges (zero, a negative number, `NaN`, exactly a minute, exactly an hour, a malformed time such as "1::30"). Run them with `node --test src/lib/format.test.ts`.

If a case reads oddly, don't change the function here: say what you found in a comment on this issue.

**Done when:** `npm run check:ui` passes and each of the four functions has tests for its normal and edge cases.

See [CONTRIBUTING.md](https://github.com/Y4dd/Sub20/blob/main/CONTRIBUTING.md) for how to build and what to run before a pull request.
```

### 2. Add tests for the number and path helpers in `src/lib/format.ts`

```
**Where:** `src/lib/format.ts` (`plain`, `sizeParts`, `sizeName`, `megabytes`, `bitrate`, `resolution`, `plural`, `baseName`, `folderOf`, `engineOf`) and `src/lib/format.test.ts`.

These are the helpers that turn numbers and paths into what the window shows, and none has a test. Their doc comments give examples to start from:

- `plain(9.7)` is "9.7" and `plain(10)` is "10".
- `bitrate(2936)` is "2.9 Mbps" and `bitrate(640)` is "640 kbps".
- `resolution(1280, 720)` is "720p".
- `engineOf("hevc_nvenc")` is "NVIDIA GPU", and a software encoder is "CPU".
- `baseName` handles both kinds of slash.
- `sizeParts(1024)` shows whole gigabytes as GB; `megabytes` turns bytes into MB where 1 MB is 1024 × 1024 bytes.

**What to do:** add `describe`/`it` blocks for these, covering the examples and the edges (zero, a value on each side of a boundary such as 1000 MB or 1 kbps below 1 Mbps, a Windows path and a Unix path, a name with no folder). Run them with `node --test src/lib/format.test.ts`.

Leave out `when`: it depends on today's date and the locale.

If a case reads oddly, don't change the function here: say what you found in a comment on this issue.

**Done when:** `npm run check:ui` passes and each listed function has tests.
```

### 3. The plan row wraps around a dangling divider at 900×620

```
**Where:** `src/lib/components/Stage.svelte`, the `.plan` list (found by the UI critique, item 9: `docs/critique/ui.md`).

**What happens:** with a clip selected in a window 900 px wide and 620 px high, the plan row ("1 min 12 s | 1080p | H.264, 2.1 Mbps | Should look good") doesn't fit on one line. The verdict drops to a line of its own, and the hairline divider that separates it from the item before is left hanging at the start of that line. A picture is in `docs/critique/ui/plan-wrap-900.png`.

**How to see it:** `npm run dev`, open `http://localhost:1420/?clips` in a browser, set the window to 900×620 (the browser's device toolbar does it), and select the first clip.

**What to do:** make the dividers appear only between items on the same line. The row is a wrapping flex list, and `.plan li + li` draws each divider as a left border. CSS has no selector for "first item on its line", so this needs a trick (for example, draw each divider as a `::before` pushed just outside its item and clip the list with `overflow: hidden`) or a small change of look (gaps instead of dividers, as the critique suggests). Either is fine, as long as the row at the usual size (1180×780) still reads the same, in the dark and the light scheme. Say in the pull request which you chose.

**Done when:**
- no divider hangs at the start of a wrapped line at 900×620, dark and light;
- 1180×780 looks the same as before;
- `npm run check:ui` passes. If you have Edge or Chrome, `npm run e2e` too.

Please attach before and after screenshots to the pull request (see CONTRIBUTING.md).
```

### 4. Move `snapStart` into a plain module and test it

```
**Where:** `src/lib/app.svelte.ts` (`snapStart`) and the engine's `snap_start` in `crates/core/src/cut.rs`.

When a result is cut shorter, its start moves back to the keyframe at or before it. The engine does that in Rust (`sub20_core::cut::snap_start`) and the window does the same in TypeScript (`snapStart`), so the handle lands where the cut will. The comment on `snapStart` says "change them together", and nothing checks that they agree: `app.svelte.ts` uses Svelte's runes, so Node can't import it to test it.

**What to do:**
1. Move `snapStart` into a plain module (for example `src/lib/keyframes.ts`) and import it in `app.svelte.ts`. It is four lines and used in one place.
2. Add a test file next to it that runs the same cases as the Rust test `the_start_moves_back_to_the_keyframe_before_it` in `crates/core/src/cut.rs`: keyframes at 0, 2, 4 and 6 s; starts of 3.9, 4.0, 3.9995 ("a keyframe printed a hair late still counts") and 0.7; and no keyframes at all, where the start stays.
3. Change the comment so it says the two are checked against the same cases.

Run it with `node --test src/lib/keyframes.test.ts`.

**Done when:** `npm run check:ui` passes, `snapStart` has the same behaviour as before, and the cases above are tested.
```

### 5. Make the empty bracket's drag-over animate by transform, not width

```
**Where:** `src/lib/components/DropStage.svelte` (`.bracket` has `transition: width 320ms`, and `.over .bracket` sets a wider `width`). Found by the Phase 2 audit, item 5: `docs/critique/audit-phase-2.md`.

**What happens:** when files are held over the empty window, the bracket grows from 720 px to 820 px by animating its width. A width transition lays the page out on every frame. The audit judged it low priority, since it only runs while files are held over an otherwise idle window.

**What to do:** get the same movement with a transform (`scaleX`), the way the window's progress bar already moves ("Progress moves by transform" in src/CLAUDE.md), so the grips and bars don't stretch. The grips are drawn inside the bracket, so check that they keep their shape at both sizes. The bracket's entrance (`@keyframes open`, which grows it from 180 px) also animates width; leave it as it is unless you can change it the same way.

The drag-over is the one in scope.

**How to see it:** `npm run dev` and drag a video file over the empty window.

**Done when:** the bracket looks the same at rest and when files are over it, in the dark and the light scheme, with no width transition on drag-over; `npm run check:ui` passes. Say in the pull request how you compared the before and after.

If the scaled version can't keep the grips' shape, say so on this issue instead: that is a useful answer too.
```

## The roadmap: a public GitHub Project (not created)

**Name:** Sub20 roadmap. **Waits for the owner's word.**

A board with the columns **Under way**, **Next**, **Later** and **Done**, and a line in its description that says there are no dates and no promised order. Each card is one issue or a short note; every card below comes from `docs/backlog.md` or the archived plan 6, not from anything new. Lite is left out on purpose while its gate is open.

| Column | Cards |
| --- | --- |
| Under way | (empty at launch; 1.0.0 is the release) |
| Next | Package managers: winget, Scoop, Flathub and the AUR, one at a time. A notice when a manual batch finishes. Paste to add: Ctrl+V adds the files on the clipboard. Undo for Remove, Clear finished and deleting a profile. Show the filmstrip's frame while a handle is dragged, instead of seeking on every move |
| Later | Pick the sound tracks per clip. A top-level "Compress with Sub20" on Windows 11. A "Send to" shortcut. A spoiler toggle, if Discord confirms the `SPOILER_` prefix. Editing beyond one trim. The window's words in one place, ready to translate |
| Done | 1.0.0 |

**When the owner creates it,** add this bullet to `CONTRIBUTING.md`'s "What to expect" (left out until the board exists, so nothing public points at a page that isn't there): "**The roadmap is public.** What is planned and what is not is on the Sub20 roadmap project [link]. It has no dates and no promised order." The same line may go in the README once P4-T5 has landed.

If the owner wants one more column, "Ideas from you", it is the place for issues people ask for.

## What to watch

`npm run stats` prints stars, downloads per release and per file, and the issues and discussions opened since a date, by title:

```powershell
npm run stats
npm run stats -- --since 2026-12-20
```

It makes one set of calls (the repository, its releases, its issues, and discussions when a token is available) and never polls or retries; if GitHub refuses a call, it stops and says when the limit resets. A token (`GITHUB_TOKEN`, or the one `gh` holds) is only needed for discussions. Downloads are GitHub's own counts; the update feed (`latest.json`), the signatures and the checksums are counted apart from the installers, since the update check reads them. The `ffmpeg-…` pre-release is the app's own FFmpeg download, and its "installers" include its source archives and build scripts. Run it for the calendar's look back on Thursday 25 February 2027, and whenever you want to know.

## Opening the five issues

Done once (done 2026-12-09), after reading the text above (the labels `good first issue` and `help wanted` exist already):

```powershell
gh issue create --repo Y4dd/Sub20 --label "good first issue" --title "TITLE" --body-file BODY.md
```

Opened 2026-12-09 as Y4dd/Sub20 issues 1 to 5, in this order, all labelled `good first issue`.
