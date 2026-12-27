---
name: task-session
description: The loop a task session follows in this project, from a fresh worktree to its report. Use it when a brief names a task ID (such as P3-T2) or a side job.
---

# Task session

You build one task (or one side job) in your own worktree, land it on `main`, and report. `CLAUDE.md` holds the rules, and its **Project config** holds the commands this procedure names by key (`install`, `check`, `local_checks`, `push`, `risky_paths`, `test_safety`).

## 0. Wait for dependencies (only if the brief names unlanded ones)
Run one background command that exits once each dependency's heading on `origin/main` reads `[built` or `[done`. Use one `grep` per dependency, joined with `&&`:
`until git fetch -q && git show origin/main:docs/phases/<file> | grep -Eq '^### P2-T1:.*\[(built|done)'; do sleep 300; done`

## 1. Start
`git fetch && git rebase origin/main` (the worktree may be cut from a stale `main`), then `install`, which also sets the pre-push hook. Run `npm run task <ID>` for your task's phase intro, section and dependencies instead of reading whole phase files. Read the other docs that `CLAUDE.md`'s "Before any work" names. If the task is in a waiting check's **blocks** list (`npm run status`), stop and report that.

## 2. Build
Build it with tests, pure logic test-first. Every graded or user-facing behaviour must be testable through `simulated_input`. Run `check` and `local_checks`. Design work follows `CLAUDE.md`'s "Design" section. Respect `test_safety`, and never leave a browser tab or process open from a test.

## 3. Review
Spawn the `reviewer` agent (`subagent_type: "reviewer"`) with the task ID and the commit the task started from.
- **Opus (pass no `model`):** when the diff touches the config's `risky_paths`, or is over about 300 changed lines.
- **Otherwise:** set `model` to the current Sonnet id.

You can't approve your own work. The reviewer's `VERDICT` line decides:
- **APPROVE:** go to step 4. A later change to the code, other than a clean rebase, needs another look.
- **CHANGES:** fix the findings, re-run the checks, and send the same reviewer the new diff with `SendMessage`. If you think a finding is wrong, send your reason instead; only the reviewer can drop it. If that reviewer can't be reached, start a new one with the last report, your reasons and any answer from the user. After three rounds without an APPROVE, treat it as ESCALATE.
- **ESCALATE:** don't land it. Commit, push your own branch (`git push -u origin HEAD`, never `main`) so the work isn't only on this computer, and report `blocked` with the question. This repository is public, so if the question is about private data, a secret, a licence, credit or public wording, don't push: say in the report that the work is local. Leave that branch as it is and start your next task on a new one (`git switch -c <name> origin/main`): rebased and pushed to `main`, the old branch would land the blocked work too. When the user's answer arrives, go back to the branch and give the answer to the reviewer for a new verdict.

## 4. Land
1. Mark your task's heading in the phase file and add its `Built:` line. That line holds the task's decisions: what was chosen and why, a sentence each. `PLAN.md` gets a line only for a decision that reaches beyond this task: a rule, the workflow, or something a later phase must know.
2. If the task has a manual check, write `docs/manual-tests/<task ID>.md` with its **Queue** line (`CLAUDE.md`, "Manual checks").
3. Commit (a subject of 72 characters at most, explicit paths), `git fetch`, then `git rebase origin/main`.
   - If the rebase brought in code, re-run the local checks.
   - Resolve a doc conflict by keeping both sides.
4. Then run `push`: fast-forward only, never force.

## 5. Confirm CI
Get the run id with `gh run list --commit "$(git rev-parse HEAD)" --json databaseId -q '.[0].databaseId'`. `--commit` needs the full SHA, and the run can take a few seconds to appear. Then run one background `gh run watch <id> --exit-status`, not a polling loop. A docs-only push may start no run.

Fix any failure before reporting. If the failing run includes another session's commit and the failure is in code yours didn't touch, don't fix it: report it. With no CI set up yet, say so and report on the local checks.

## 6. Report
Only once CI has finished (a blocked report has no CI run to wait for). The first line is one of:
- `<task ID>: done`
- `<task ID>: built, manual check queued`
- `<task ID>: blocked: <reason>`, then on its own line the one question for the user and the answer you recommend, and the branch it is on

Then give:
- the commit hash;
- the CI result;
- the reviewer's last `VERDICT` line, and any finding it dropped with the reason;
- any rule opt-outs added;
- a **PLAN.md** block, ready to paste, with only the decisions-log lines that reach beyond the task (often none).
