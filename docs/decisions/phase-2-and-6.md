# Decisions: Phases 2 and 6

Moved from `PLAN.md` on 2026-12-22, both phases being done.

- 2026-12-09: **Phase 2 built; Phase 3 planned** (8 tasks, from plans 3 and 7, the backlog and no GitHub issues). **Phase 3 skips its design round:** it changes almost no interface (T5's focus and `inert`), and Phase 2's audit (P2-T9) just ran.
- 2026-12-09: **Discord's tiers checked** (owner, P2-T5): Free 20 MB, Nitro Basic 50 MB, Nitro 1 GB; server boosts give 50 MB at level 2 and 100 MB at level 3, so the "Server boost" preset becomes 100 MB and 500 MB goes (P2-T12). Phase 2's taste checks passed. No must-pass waits before Phase 3 now, so Phase 4 may be planned.
- 2026-12-21: **The plan row shows the bitrate the encode uses** (owner), as P6-T9, for 1.0 and not 0.9.7: P6-T3's cap made the shown number too high for clips that already fit. It is Phase 6's ninth task, one over the usual eight.
- 2026-12-21: **0.9.7 also waits for Copy diagnostics to leave out the source's metadata** (P6-T1's follow-up): FFmpeg's log can hold a clip's location, and the beta asks people to paste it in public.
- 2026-12-21: **Phase 6 planned, ahead of 1.0** (owner): three faults reproduced in the engine (a clip's location kept in the result, an undecodable second sound track failing the job, a clip that fits growing to fill the limit), three found by reading, the public words, and 0.9.7. **Phase 7 planned, after 1.0**: five small tasks, with a four-rule test for features in its file. No feature goes in before 1.0.
- 2026-12-22: **0.9.7 published** (owner), and the site with it, the write-up included. Checked live: the update feed says 0.9.7, all 13 pages answer and name themselves as canonical, and every download link on the site works.
