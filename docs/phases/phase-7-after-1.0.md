# Phase 7: Small things after 1.0

**Status:** see `PLAN.md`. **Depends on:** 1.0.0 published (P4-T7). **Read first:** `CLAUDE.md`, `DESIGN.md` for T1

## Goal
The few features the December research found worth having, each extending something Sub20 already does. Nothing here is built before 1.0.

## In scope
Five tasks. **The test every feature passes** (2026-12-21):
1. It removes a step, a wait or a failure between a clip on disk and that clip in the chat.
2. It is still the same clip, only shorter and smaller, and Sub20 uploads nothing.
3. Someone who drops one clip and presses Compress never sees it.
4. A new ability, not an extension of one, waits until two people ask for it.

## Out of scope
- **Later, if two people ask:** sound tracks per clip (first in line), cutting out a middle part, undo, a spoiler toggle, copying automatically, a tray on Linux, translations.
- **Not planned:** crop and 9:16, joining clips, GIF, text and effects, sending to Discord by webhook or token, hosted links, recording.

---

## Tasks

**Order:** T4 first, since it brings people. Then T1, T2 and T3 one at a time: all three change `src-tauri/src/lib.rs`, `types.ts` or `app.svelte.ts`. T5 any time.

### P7-T1: Copy all finished clips
**Depends on:** P4-T7. **Model:** Opus.

Compressing is batched, copying is one clip at a time. After a batch, one link copies every finished result as separate files (`copy_file` already hands the clipboard a list of one). It shows only with two or more finished clips. Lite hides it.

**Acceptance.** Automated: a shell test that a path which isn't a result is refused, and a window spec. Manual: paste three results into Discord once.

### P7-T2: Taskbar progress, and a notice when a batch finishes
**Depends on:** P4-T7. **Model:** Opus.

Backlog 18 and its new half. Progress on the taskbar icon while jobs run, and one notice when a manual batch ends and Sub20 isn't in front. `Notices::see` follows watch jobs only today; the same rules about games hold.

**Acceptance.** Automated: unit tests for when the notice shows and what the bar says. Manual: one look on Windows.

### P7-T3: Paste to add
**Depends on:** P4-T7. **Model:** Opus.

Ctrl+V adds the video files on the clipboard, through the same path as a drop. Sub20's own result, often what the clipboard holds, is left out with a short notice. The keys sheet, the table in `docs/using-sub20.md` and `vim()` stay in step.

**Acceptance.** Automated: a core or shell test for the file list, a window spec on the mock. Manual: none.

### P7-T4: winget
**Depends on:** P4-T7. **Model:** Sonnet.

A manifest for the installer, checked against winget's current rules, prepared for the owner to open as a pull request. Read first whether an unsigned installer is accepted. Scoop, the AUR and Flathub stay in the backlog as `help wanted` candidates.

**Acceptance.** Automated: winget's own validation of the manifest. Manual: the owner opens the pull request.

### P7-T5: Can Sub20 be a Microsoft Store package?
**Depends on:** none. **Model:** Opus.

An answer, not a feature. Microsoft [signs MSIX packages in its Store for free, with no SmartScreen warning](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options). Find out whether the app works as one: the bundled FFmpeg, the tray, start at sign-in (a registry value today), Explorer's menu, the folder watch, the app data folder, and the updater, which the Store would replace. Say what would change, how long it would take, and what the owner must show publicly (the account's name). Building a package on this machine is fine; installing one waits for the owner.

**Acceptance.** A short report in this section, with a yes or no. Manual: none.

---

## Open questions
- None yet.
