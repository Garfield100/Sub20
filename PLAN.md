# Sub20: Plan

Sub20 trims clips and compresses them under Discord's size limit, on the GPU, in a Tauri desktop app for Windows and Linux, with Sub20 Lite in the browser. From here: a full critique of the app, its fixes, then 1.0 out and posted. MIT.

> **This file holds the phases, the decisions that reach beyond one task, and open questions.** Phase details and each task's own decisions live in `docs/phases/`; `npm run status` prints each phase's open tasks and the manual checks waiting. Phases are open to discussion: to change one, propose it to the owner, then update the phase file and log the decision here. Keep this file under about 12 KB; older decisions move to `docs/decisions/phase-N.md` at each phase's end. Product decisions live in the `CLAUDE.md` of each folder; the history before this plan is in [`docs/plans/`](docs/plans/README.md) (archived 2026-12-08).

---

## The user
The owner, alone: a developer who records game clips (NVIDIA app, Windows) and sends them to Discord, and built Sub20 to stop re-encoding by hand. They test in 15-minute sittings, sporadically, about two a week. Success a month from now: **1.0 is out and posted.** Before that they want the app critiqued end to end (performance, usability and UI, feature completeness, code quality) and the worth-it findings fixed.

### Priorities (ranked by the owner)
1. The critique and its fixes.
2. Reliability: never over the limit, never lose a file.
3. The 1.0 launch.
4. Sub20 Lite past its gate (it doesn't hold up the launch).

### Environment
As `CLAUDE.md`'s Environment: Windows 11 with an RTX 5070 Ti (verified), CI on Ubuntu and Windows. Unverified: GPU encoders other than NVENC, the installed Linux build.

---

## Phases

| Phase | Goal | Status |
|---|---|---|
| 0 | Harness: one `check` that passes, the hook, CI running it, the mock driven by a browser test, fixes the audit found blocking | done |
| 1 | The critique: performance, usability and UI, feature completeness, code quality, each as ranked findings; the owner picks | done |
| 2 | The critique's fixes (the owner's picks, at most 8) | done |
| 3 | Reliability and the beta's close: plans 3 and 7's open work, one hardware sitting | built (T7 closes on 10 January 2027 with whatever has come in; T8 waits on SignPath, which holds nothing) |
| 4 | 1.0 and the launch (plan 5) | in progress (T1, T2, T5, T9 done; T3, T4 built; T8 done 2026-12-23 and live; T7, the 1.0.0 release, is planned for 12 January 2027, after Phase 6) |
| 6 | Safe before 1.0: the faults the December research found, true public words, 0.9.7. Runs before Phase 4 ends | done (0.9.7 published 2026-12-22; T2 not tried on a real iPhone clip) |
| 8 | Found before 1.0: the two faults the December critique reproduced, one Discord check, CLAUDE.md made true. Runs before P4-T7 | in progress: T1, T2, T4, T5 and T6 done (0.9.8 published 2026-12-23); T3 waits on its Discord check |
| 5 | Lite past its gate (plan 4) | T1 and T2 done 2026-12-23; the gate itself waits on clips from other browsers and GPUs |
| 7 | Small things after 1.0: copy all, finished notices, paste to add, winget, the Store question | not started |

Check budget: 15 × 2 = **30 minutes** of manual checks per phase at most. Hardware and Discord steps are batched, spread across phases to fit.

### The owner, now
- **First: ask your friends** (`docs/launch/beta-post.md`, 10 minutes), one at a time, not in a server. The wait for testers ends on 10 January.
- **Then submit Sub20** to AlternativeTo (`docs/launch/alternativeto.md`, 10 minutes), the two newsletters (`newsletters.md`, 10) and the blogs (`blogs.md`).
- Open the installed Sub20 and check it offers 0.9.8, then take it: nobody has installed it yet. In the same sitting, paste one MKV into Discord (`docs/manual-tests/P8-T3.md`).
- Open the triage task at claude.ai/code/routines and check its GitHub trigger: it had no run on record on 23 December, and Y4dd/Sub20#9 waited for the inbox.

---

## Decisions log
Phases 0 and 1: [`docs/decisions/phase-0-1.md`](docs/decisions/phase-0-1.md). Phases 2 and 6: [`docs/decisions/phase-2-and-6.md`](docs/decisions/phase-2-and-6.md).
- 2026-12-09: **Phase 4 planned** (8 tasks; the launch). P3-T6's Windows half passed (owner); its Arch half waits. Phase 4 keeps its design round (T8): it changes the site.
- 2026-12-09: **Phase 4's questions answered** (owner): the address stays `y4dd.github.io/Sub20` (P4-T1 dropped, 5.4 to the backlog); **1.0 ships unsigned**, signing in a 1.0.x if SignPath grants it, so P3-T8 no longer holds Phase 3's close or 1.0; **no visit counter** on the site; the demo is an animation drawn from the window; the routine promises two-day answers for a month, a public Project and five good first issues, with no release cadence; the site deploys on `v*` tags; the phone videos wait for Lite; the posts say only NVIDIA was tried. `P3-T2 passes` (owner).
- 2026-12-09: **Issue #2 taken into the plan** (owner) as P4-T9; #1 assigned to its volunteer, XiaoBeiAjie.
- 2026-12-09: **The GitHub inbox** (owner): the Main Agent triages issues, pull requests and discussions with `npm run inbox`, at each sitting and every 20 minutes while it runs; no separate agent. Agents may post labels, assignments and one short acknowledgement per thread without asking; everything else is drafted for the owner. Contributors' code is never run on the owner's machine.
- 2026-12-09: **New GitHub threads answered in minutes** (owner): a cloud scheduled task labels and acknowledges each issue and pull request others open (CLAUDE.md's `github_events`; no connectors). **Issues for outsiders** (owner): only work agents can't do (other GPUs, Linux distributions, packaging) or teaching work, outside `risky_paths` and `hot_spots`, one home per item, and a public issue stays the outsiders' (CLAUDE.md, "GitHub issues"). CONTRIBUTING asks contributors to say when an AI tool wrote much of a change, and releases a claim after two weeks without a pull request. The daily reminder of waiting threads was dropped.
- 2026-12-10: **No Agent Teams for now** (owner): Claude Code's experimental Agent Teams would replace the Main Agent and worker pool badly here: teammates share one checkout (no worktree each), aren't restored on resume, can't start the reviewer, inherit the lead's permissions, and cost several times a session (the docs say about 7× in plan mode), with no measured gain in quality. Revisit if teammates get a worktree each and survive a resume, or a task needs workers to talk mid-task.
- 2026-12-21: **1.0 no longer waits on testers, Linux or SignPath** (owner). Nothing had been posted and no application made. The wait for testers ends on **10 January 2027** with whatever has come in; 1.0.0 is planned for **12 January**, and only an open crash, lost-file or over-limit bug holds it. **The Arch check is skipped**: Sub20 says publicly that Linux is untested. Don't apply to SignPath yet: it asks for a reputation (1 star today). Apply at about 100 stars and two outside write-ups (the Main Agent's figures; SignPath publishes none).
- 2026-12-21: **One post a week from 26 January 2027**, in place of the 17-day calendar (owner): the owner has two 15-minute sittings a week. Any Hacker News text is written by the owner, never drafted: the site bans generated text.
- 2026-12-21: **A root page and canonical links** (owner): `Y4dd/y4dd.github.io` is a repository of its own, holding a small page and a `robots.txt` that names `/Sub20/sitemap-0.xml`, because Search Console had not fetched the sitemap for weeks and Google showed the site as "GitHub Pages documentation". Every page of the site also names itself as canonical (P6-T7), which reverses "no canonical until there is a domain". The page says Linux is untested: change it when that changes.
- 2026-12-22: **The inbox runs once a day** (owner), at about 09:07, and at each sitting, in place of every 20 minutes.
- 2026-12-22: **The Intel and AMD issue is open** (owner): Y4dd/Sub20#8, "help wanted", from `docs/launch/beta-post.md`. Indexing was requested in Search Console for five guides, the download page and the write-up.
- 2026-12-22: **A critique before 1.0** (asked for by the owner): the plan, Phase 6's changes, Lite's encode path and the backlog's hard-rule items. It proposes Phase 8, P5-T1 and P5-T2; the rest was answered by 2026-12-24 (below).
- 2026-12-22: **P8-T1 and P8-T2 start now** (owner), aiming for a 0.9.8 before the wait for testers ends on 10 January. Its tag is still the owner's word.
- 2026-12-23: **P8-T5 starts, ahead of 0.9.8** (owner): P8-T2 found that trimming a `.ts` recording can lose the first seconds of its picture unsaid.
- 2026-12-23: **Finish the plan and polish the site** (owner): everything that needs nobody runs now. P5-T1, P5-T2 and P8-T4 are taken, P4-T8 is kept and rewritten as the site's polish, and the check-free bugs in the backlog are side jobs. Features stay after 1.0; tags, posts and the site's deploy stay the owner's.
- 2026-12-23: **Side jobs from the backlog went into 0.9.8** (within the owner's "finish the plan"): the watch's retries, the encoder report, Options' numbers and `h264_nvenc`'s aim on short clips. The rule that kept 1080p after a near miss was measured and left out: the smaller picture scored better in 7 of 11 cases.
- 2026-12-23: **More side jobs went into 0.9.8 before its tag** (the same goal): settings that never saved, a blank window, the watch's ways past its question, and what Replace may bin. The two about Replace began as: Replace keeps the original when picture is missing at the start or in the middle, which falls under "never lose a file"; then a lighter fix for a trim that begins in a still. That one failed its review too (it would lose originals that stay today), so it waits until after 1.0 (`record.md`, "A trim that begins in a still").
- 2026-12-23: **The release page points to Sub20 with FFmpeg first** (owner): one table, the files without FFmpeg folded away as optional, names that say the system, and no `.sig` files, so GitHub shows every download (`src-tauri/CLAUDE.md`, "Releases").
- 2026-12-23: **0.9.8 published** (owner), the watch's "Delete them" included, and the site with it. The draft was published while its files were still building, so 0.9.8 had no complete set of files for three minutes and the site was built without download links; it was built again (51481282826). Checked live: the update feed says 0.9.8, all 13 pages answer and every download link works.
- 2026-12-23: **AlternativeTo, two newsletters and the blogs come before 1.0** (owner). The repository had 8 visitors in 14 days, so finding people comes first: friends one at a time, places people search, and writers. No posts in Discord servers that don't know the owner. Reddit and Show HN keep their dates.
- 2026-12-24: **The critique's last questions answered** (owner). **P6-T2 closes** as not tried on a real iPhone clip; a clip that fails becomes a bug report. **`docs/research/`** stays on the owner's computer, uncommitted. **`lightningcss` (MPL-2.0) is accepted** as a build tool, as axe-core is for the tests: Vite minifies the window's, Lite's and the site's CSS with it, and it is never shipped or edited. **Y4dd/Sub20#9** was answered on the pull request on 23 December: no features before 1.0, and changes asked for.
- 2026-12-24: **Nothing lands without the reviewer's APPROVE** (owner), the Main Agent's own changes included, apart from `PLAN.md` and `docs/`. A question only the owner can answer goes in Open questions below with a recommended answer; the task waits on its own branch and other work goes on.
- 2026-12-25: **Reddit's calendar changed** (owner): r/software moves to Wednesday 27 January (its rules), r/SideProject is added on 23 February, the look back moves to 4 March, and r/opensource is dropped (it bars projects made with AI). How to post there: `docs/launch/README.md`, "Posting on Reddit".
- 2026-12-29: **Quality first is automatic, with no setting** (owner, on PR 9): when the part kept is already under the limit, try quality 20 first; otherwise go straight to the size. After 1.0, and after a check on more clips. The contributor was asked to make the change or hand it over. Figures: `record.md`, "A set quality first".

---

## Open questions
Every decision waiting on the owner, one line each, deleted once answered: the question, the answer the agent recommends, and the tasks it blocks. For example: `- **Ship without testing in Safari?** *Yes, and say so in the README.* Blocks: P3-T4.`

None waiting.
