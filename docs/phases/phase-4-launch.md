# Phase 4: 1.0 and the launch

**Status:** see `PLAN.md`. **Depends on:** Phase 3 (no open crash, over-limit or data-loss bug). **Read first:** `CLAUDE.md`, [`../plans/5-launch.md`](../plans/5-launch.md)

## Goal
1.0.0 released and posted. Serves priority 3.

## In scope
Outline; briefs from the archived plan 5 when this phase starts: the demo cut for the site and README (5.1), real numbers on the site (5.2), the write-up (5.3), the address (5.4), visits or none (5.5), release 1.0.0 (5.6; its sitting includes an update from the tray, moved from P0-T8: with "Check for updates" on, start Sub20 from the Start menu, close the window, choose Update to x.y.z in the tray; it comes back in the tray with no window at the new version. Run it sooner if a release goes out before then), drafts for every post (5.7; the beta post exists in `docs/launch/`), the calendar (5.8), the routine afterwards (5.9), what to watch (5.10). Drafts may be written earlier, in idle time.

## Out of scope
Lite, if its gate is still open (1.0 launches the desktop app alone).

---

## Tasks

**Order:**
- **Wave 1, now:** T2, T3 and T4 need nothing from Phase 3 or the owner to start. (T1 was dropped: the address stays.)
- **Wave 2, on inputs:**
  - T6 once the testers' numbers are in, and the owner has answered on visits.
- **Wave 3:**
  - T8 after T2, T5 and T6.
  - T7 last, once Phase 3 has closed.
  - The posts go out after T7 is published, on T3's calendar.
- **Shared files:**
  - `README.md` is changed in turn by T1 (the address), T4 (the routine), T5 (the demo at the top) and T7 (signing and the version), never by two at once.
  - `Base.astro` is changed by T1 (the canonical link) and T6 (the counter).
  - `index.astro` is changed by T5 and T6.
  - T3's Show HN draft links T2's page, so it takes the address once T2 has landed.
  - Only T7 edits `CHANGELOG.md` beyond its own line.
- **Needs Phase 3:**
  - T6 needs P3-T7's reports: the testers' before-and-after sizes and their permission to quote.
  - T7 needs:
    - P3-T7's list of open reports, with no crash, over-limit or lost-file bug among them;
  - The Arch check was skipped (owner, 2026-12-21): the drafts, the site and the notes say Linux is untested (P6-T7). 1.0 ships unsigned (owner, 2026-12-09); signing comes in a 1.0.x if SignPath grants it.
- **Check budget:** about 11 of 30 minutes, plus 3 if T8's fixes need a taste step.
  - **One hardware sitting (T7):** about 8 minutes.
  - **One taste step (T5):** about 3 minutes.
  - **No Discord sitting:** nothing in this phase changes what reaches Discord.
- **The owner's time outside checks:**
  - recording the demo, about 10 minutes;
  - the CNAME record and the Pages setting, about 5 minutes;
  - reading the write-up, about 10 minutes;
  - reading the drafts, about 20 minutes over two sittings;
  - tagging, publishing, and posting on the calendar's days.

  Reading drafts and posting are approvals, not manual checks (`human_checks` doesn't list them), so they sit under each task's **Needs the owner**.
- **Lite:** out, unless Phase 5's gate passes first. No draft, hero or post names it, and it stays at `/app` and in the site's Lite section as it is.
- **Sources:**
  - the In scope list above, with the update from the tray moved from P0-T8;
  - plan 5's 5.1 to 5.10, and its "Needs the owner";
  - plan 1's leftovers: the address (set aside 17 November 2026) and indexing;
  - plan 2's 2.4 to 2.8, the way 0.9.0 went out;
  - plan 3's exit criteria;
  - P3-T8's "after the grant";
  - `docs/backlog.md`: nothing in it is launch work. Its plan 6 lines feed T4's roadmap.
  - `docs/launch/` is not in this worktree. It is untracked in the main checkout, which holds only `beta-post.md`, so no other draft exists yet.

### P4-T1: The address: Sub20 on a subdomain of amjad.sh [done 2026-12-09]
**Depends on:** none. **Model:** Opus.

Plan 5's 5.4. **Only if the owner still wants it:** the subdomain was set aside on 17 November 2026 (plan 1). If the answer is no, this task records it, moves 5.4 to the backlog and closes, and `y4dd.github.io/Sub20` stays the address for 1.0.

**Needs the owner:**
- the CNAME record at Porkbun: host `sub20`, pointing at `y4dd.github.io`;
- then the custom domain set in the repository's Pages settings. That is an account setting: the owner sets it, or the agent sets it on their yes.

**Built:**
- **The workflow:** `pages.yml` already takes `SITE_URL` and `BASE` from the Pages step's outputs. Check that a run after the move builds with the new origin and `BASE=/`, and edit the workflow only if it doesn't. Add a `CNAME` file only if an Actions deploy turns out to need one.
- **A canonical link** in `Base.astro`. CLAUDE.md's site decisions leave it out until there is a domain; the report gives the Main Agent that line to change.
- **The written-out links:**
  - the README's nine;
  - `scripts/collect-release.mjs`'s code-signing link, with its test;
  - anything else `grep -rn y4dd.github.io` finds outside `docs/plans/`.
- **Every old address still lands:** a script reads the old sitemap and checks that each `y4dd.github.io/Sub20/…` page reaches the same page at the new address.
- **Lite installed at the old address:** check what it does after the move, in headless Edge, and say so in the report. Installs and stored results belong to an origin.

**Needs the owner, after the move:** a Search Console property for the new address, with the sitemap submitted, and the same in Bing. Keep the old verification tag, which proves ownership of the old property.

**Acceptance.**
- **Automated:**
  - the old-link script, run against the live site;
  - a `BASE=/` build passing the site's checks;
  - `collect-release`'s test.
- **Manual:** none.
- **Timing:** before T3's drafts are final and before T7's release notes, which carry the address.

**Result (owner, 2026-12-09):** no. `y4dd.github.io/Sub20` stays the address for 1.0; 5.4 goes to the backlog. Nothing was built.

### P4-T2: The write-up: hitting an exact file size with hardware encoders [done 2026-12-22]
**Depends on:** none. **Model:** Opus.

Plan 5's 5.3: a page on the site, through `Doc.astro`, written as a person explaining how it works, not as an advert. It covers:
- the strict limit, and the measured retry (`lower_bitrate`, `SIZE_RETRIES`);
- encoders that can't reach low bitrates: `h264_nvenc`'s floor near 600 kbps, and the 5% rule that hands over to the CPU;
- the first aim per GPU encoder, 7% under (P2-T2);
- the planner's choice of resolution;
- the same planner compiled to WebAssembly. Lite is named only as where that code runs, unless Phase 5's gate has passed.

**Every number** comes from `CLAUDE.md` or `docs/plans/record.md`, with its date and hardware. The task's Built line lists each figure and where it came from.

**Where it goes:** the address and the links to it (the guides page, the footer, the README) are the task's choice. It is not a guide, so it doesn't join `GUIDES`.

**Needs the owner:** reading it, about 10 minutes.

**Acceptance.**
- **Automated:** `copy-lint`, `check.mjs` and `consistency.mjs` on a `BASE=/` build. Lighthouse stays 95 or more on a phone.
- **Manual:** none.

**Built:** `site/src/pages/exact-file-size/`, "Hitting an exact file size with hardware video encoders", waiting on the owner's read. Nothing is published: the page goes live with the next Website run or release.
- **Where:** `/exact-file-size/`, on `Doc.astro`, linked by one line under the cards on the guides page.
  - The footer (`Base.astro`) belongs to T1 and T6, and the README to T1, T4, T5 and T7, so neither links it yet.
  - A README link would also be dead until a Website run.
- **The heading says "video encoders":** `consistency.mjs`'s `copy-headline` fails an h1 that doesn't name what Sub20 is.
- **A new measurement:** `h264_nvenc`'s floor, in `record.md` ("`h264_nvenc`'s floor on a busy 720p30 clip").
  - CLAUDE.md's 600 kbps and 691 kbps figures weren't in `record.md`, so they were measured again: 624 kbps when asked for 300, and 712 kbps at constant quantiser 51.
  - The page uses these. CLAUDE.md's 691 came from another clip.
- **The retry as built:** a stuck hardware retry steps down a picture size before the CPU (P2-T2's `smaller`). CLAUDE.md's Engine decisions still says it "moves to the CPU at once".
- **Every figure and where it came from:**

| On the page | Source |
| --- | --- |
| 20,971,520 bytes; 20,971,000 taken and 20,972,000 refused on 12 November 2026 | `record.md`, "Settled first" |
| × 8192; 8388.6; about 2.3% for the container | `plan.rs` `KBIT_PER_MB`; CLAUDE.md, Engine decisions |
| Sound at most 34%; floors of 24 (Opus) and 48 (AAC) kbps | CLAUDE.md, "Planning is pure" |
| Refused under 24 kbps | `plan.rs` `MIN_VIDEO_KBPS` |
| 2 hours at 20 MB holds 37 minutes at most | `record.md`, "Real clips" |
| 26 cases, 8 December 2026, RTX 5070 Ti; over 5, 20, 19, 3, 5, 0 of 26; medians 96.4, 102.5, 101.8, 96.0, 98.5, 94.8%; largest 106.6, 109.7, 115.7, 103.5, 106.6, 98.8% | `record.md`, "First tries per encoder" |
| HEVC and AV1 over by 0.2 to 9.7%, once 15.7%; SVT-AV1 at 60 to 69% | the same |
| Retry: scaled by the miss with 3% to spare, or the miss subtracted with a quarter to spare | `plan.rs` `lower_bitrate` (× 0.97; × 1.25) |
| Up to two retries | `plan.rs` `SIZE_RETRIES` |
| The Finals at 20 MB: 2.4% over on `libx264`, retried at 4980 kbps, 19.43 MB | `record.md`, "Performance (P1-T2)" |
| 2-hour 4K at 500 MB: 3.9% over on `h264_nvenc`, then 491 MB | `record.md`, "Real clips" |
| The over-limit message's three fixes | `engine.rs` `over_limit` |
| 300 → 624, 450 → 627, 600 → 635, 900 → 931 kbps; QP 51 → 712; `libx264` 292 and 444; about 620 | `record.md`, the floor (this task) |
| Less than 5% smaller means stuck | `engine.rs` `when_over` (0.95) |
| Next smaller picture, 720p or more, then the CPU at the planned picture | `plan.rs` `smaller`, `SMALLEST_STEP`; CLAUDE.md, Engine decisions; `record.md`, P2-T2 |
| 1.5% over, 24.7 s through `libx264`; 720p at 95.4% in 18.2 s | `record.md`, P2-T2 |
| Aims of 7, 7, 4 and 3%; over 20 → 3, 19 → 4, 3 → 0, 5 → 3 of 26 | `plan.rs` `first_aim_margin`; `record.md`, P2-T2 and "A first aim for the CPU encoders" |
| `h264_nvenc` under 30 s: 0.6 s of video, 20% at most; over 193 → 66 of 304; 18 recordings | `plan.rs` `first_aim_margin`; `record.md`, "First tries on short clips" |
| `libx265`'s one recording at about 6%, about 7% to bring it under | `record.md`, "A first aim for the CPU encoders" |
| HEVC at 10 MB: 3 tries in 22.4 s, then 2 in 15.7 s | `record.md`, P2-T2 |
| `h264_nvenc` under in 21 of 26; SVT-AV1 in all 26 | `record.md`, "First tries per encoder" |
| Ladder 2160p to 240p; 550 good, 220 rough; ties to the larger | `plan.rs` `LADDER`, `DENSITY_OK`, `DENSITY_FLOOR`; CLAUDE.md |
| `shorter_trims_never_look_worse` | `plan.rs`'s test; CLAUDE.md |
| The planner's WebAssembly, about 170 kB | `record.md`, "Sub20 Lite" |
| FFmpeg 9.0, NVENC only; other GPU encoders only fell back | CLAUDE.md, "Verified, and not" |

- **Checks** (`BASE=/` build, taste skill 2.5.1):
  - **`copy-lint`:** 0 FAIL, 1 WARN on the page. The WARN, `copy-stat-strip`, is the measurement tables, kept. The guides page has 0 FAIL and 0 WARN.
  - **`check.mjs`** at five sizes: no findings.
  - **`perf.mjs`:** 0 FAIL, 2 WARN. Blocking time 0 ms, layout shift 0, and LCP is the lead.
  - **`consistency.mjs --quick`** at 1440 and 390: every FAIL is one `compress-video-for-discord` also gets, since the kit judges a text page by its landing-page rules.
  - Looked at in light and dark at 1440, and at 390.
- **Lighthouse not run:** it isn't installed on this machine. The page adds no image, script or font to `Doc.astro`.

### P4-T3: Drafts for every post, and the calendar [built 2026-12-09, the owner's reading pending]
**Depends on:** none. **Model:** Sonnet.

Plan 5's 5.7 and 5.8. The drafts go in `docs/launch/`, one file each, written as a person and not as an advert. They are committed, unless the owner says to keep the folder untracked (Open questions). Then the files go to the shared notes folder for the Main Agent to place.

**The drafts:**
- **Show HN:** leads with the engineering and links T2's page.
- **Reddit:**
  - r/rust, r/tauri and r/sveltejs, on how it's built;
  - r/opensource, r/software and r/coolgithubprojects;
  - r/discordapp, then the game communities where clips are shared.

  Each draft opens with that subreddit's rules on self-promotion, read from the subreddit that week, quoted with the date and a link. Never from memory.
- **Directories:**
  - AlternativeTo, beside the online compressors, HandBrake and LosslessCut;
  - Product Hunt;
  - the text of pull requests to awesome-tauri, awesome-rust, awesome-ffmpeg and awesome-svelte, each after reading that list's contribution rules.
- **A short video script:** "Discord says file too large? Fix it in 5 seconds", for a PC. The iPhone and Android scripts need Lite, so they are written only if Phase 5's gate has passed.

**What no draft says:**
- that Sub20 is signed, before P3-T8's grant;
- that Intel, AMD or VAAPI encoders are verified;
- that there is a macOS desktop app;
- anything about Lite, while its gate is open;
- any number that isn't in `record.md` or `CLAUDE.md`, or any quote nobody gave. Each draft notes where its numbers came from, in a comment.

**The calendar:** `docs/launch/README.md` spreads the posts over about two weeks from the day 1.0.0 is published, with different audiences on different days and an empty line under each for what happened.

**Needs the owner:** reading each draft (about 20 minutes, over two sittings), then posting them on the calendar's days. Nothing is posted from here.

**Acceptance.**
- **Automated:** none; the drafts are prose. The Built line lists each draft's figures and their sources.
- **Manual:** none.

**The calendar, changed** (owner, 2026-12-21 and 2026-12-25; P6-T7 writes it into `docs/launch/README.md`): one post a week, small places first, and a slipped week moves the rest.
- **18 to 24 January 2027:** the awesome-svelte pull request. (AlternativeTo moved to December, owner, 2026-12-23.)
- **Wed 27 January:** r/software or one game community, whichever's rules allow it.
- **Tue 2 February:** r/tauri or r/rust, one of them.
- **Tue 9 February:** Show HN, only with a free hour that day and an account Hacker News lets post one.
- **Tue 16 February:** r/discordapp or a game community.
- **Tue 23 February:** r/SideProject.
- **Thu 4 March:** look back, and go on or stop.
- **Dropped:** r/opensource, which bars projects made with AI.
- **Parked:** r/sveltejs, r/coolgithubprojects, Product Hunt, the short video, awesome-rust (its 50 stars), awesome-ffmpeg.

**Built:** 17 files in `docs/launch/` beside `beta-post.md`: the calendar (`README.md`) and one draft each for Show HN, eight Reddit posts (r/rust, r/sveltejs, r/tauri, r/opensource, r/software, r/coolgithubprojects, r/discordapp, and a template for a game community), AlternativeTo, Product Hunt, pull requests to awesome-svelte, awesome-rust and awesome-ffmpeg, a note that awesome-tauri takes no applications, and the PC video script. Each file's comment lists its figures and sources; all come from `record.md` or `CLAUDE.md` (P1-T2's table and window numbers, the first-try counts of 26 and the 7% aim, the 691 kbps floor, 24.7 s against 18.2 s, the generated hour at 481 MB, 37 minutes, the 20,971,000/20,972,000-byte upload, the nine NVIDIA clips at 88 to 99.7%) and the owner's Discord check (P2-T5, P2-T12). Decisions:
- **Rules.** Hacker News's Show HN page and the awesome lists' contributing files were read on 2026-12-09 and are quoted with their links. Reddit (blocked in the browser pane, a login wall for plain requests), AlternativeTo and Product Hunt (403) refused automated access, so those drafts carry a marked `[[RULES]]` block saying so, to be filled the week of posting: rules read now would be stale by then anyway, and nothing was worked around.
- **Owner's answers (2026-12-09).** No draft says anything about signing, apart from Show HN's "If asked" list; the address is `y4dd.github.io/Sub20`; the phone videos are dropped; the posts say only NVIDIA's encoder was tried and the CPU takes over when one fails; no release cadence. The video reuses T5's animation, not a screen recording with a real Discord.
- **Show HN** submits the repository, not T2's page: Show HN's own page says blog posts are off topic, so T2's page (`[[WRITE-UP]]`) goes in the first comment. Don't post until it exists.
- **No post** mentions Lite or the planner's WebAssembly build. Linux wording carries `[[ARCH]]` until P3-T6's Arch pass. The two generated clips (the hour, `game.mp4`) are called generated.
- **awesome-tauri** takes no applications (its contributing file, 2026-12-09), so no pull request; awesome-rust needs 50 stars or 2000 downloads (`[[METRIC]]`); awesome-ffmpeg's categories have no home for an app, so its file says ask in an issue first.
- **Calendar:** day 0 a Monday, 17 days, weekends empty, one community a day, an empty line under each for what happened.
- **Unverified, flagged in the files:** the claim in the compare page that HandBrake has no setting for a file size (check its current version before posting; it is a claim about someone else's tool).

### P4-T4: The routine afterwards, and what to watch [built 2026-12-09, the Project waits for the owner]
**Depends on:** none. **Model:** Sonnet.

Plan 5's 5.9 and 5.10.

**The routine:** written into `CONTRIBUTING.md` and the README where it concerns other people. Each commitment is written only once the owner has said yes to it (Open questions):
- issues answered within two days for the first month;
- a release every two to four weeks, with a short changelog post;
- a public roadmap;
- five or more `good first issue` tasks open at any time.

**The roadmap and first issues:** drafted from `docs/backlog.md`'s plan 6 lines and its small, hardware-free items. They are written as a file first. Opening issues or a GitHub Project is public, so they are created with `gh` only on the owner's yes.

**What to watch:** one script (`npm run stats`), which prints:
- stars;
- downloads per release and per file, from GitHub's API;
- issues and discussions opened since a date, by title.

It makes one set of calls per run and never polls, because of the API limit the workers ran into. A unit test sums downloads from a saved API response.

**Acceptance.**
- **Automated:** the script's test.
- **Manual:** none.

**Built:** 2026-12-09. The owner's answers (2026-12-09): issues answered within two days for the first month, a public Project, five `good first issue`s, no release cadence.
- `CONTRIBUTING.md` has "What to expect": the two-day answers and the five issues. The roadmap line is left out until the Project exists, so nothing public points at a page that isn't there; the line is ready in `docs/launch/routine.md`, and the README's mention waits for P4-T5.
- `docs/launch/routine.md` holds the five issue texts (opened as Y4dd/Sub20 issues 1 to 5 before the push, so CONTRIBUTING never promises what is not there), the roadmap as a Project draft (not created: the owner's word) and how to read the stats. The five issues are picked from `docs/backlog.md` and the critique files for being small and needing no hardware: tests for the time helpers and for the number and path helpers in `format.ts`; the plan row's dangling divider at 900×620 (ui.md 9, still there on the mock); `snapStart` moved into a plain module and tested against the Rust cases; the empty bracket's drag-over by transform (audit 5).
- `npm run stats` (`scripts/stats.mts`): three calls (repository, releases, issues since a date), a fourth for discussions only with a token (`GITHUB_TOKEN`, else `gh auth token`; GitHub serves discussions only over GraphQL). A refused call stops the run with the reset time and retries nothing. Downloads are shown in all and as installers (without `latest.json`, the `.sig` files and the checksums, which the update check and the update itself read). Its test sums a saved response (`scripts/fixtures/releases.json`, the real one from 2026-12-09: 351 in all, 182 installers over 8 releases) and checks the call count and the refusal. shortcut: the first 100 releases and issues only; page them if a repository ever has more.


### P4-T5: The demo, cut for the site and the README [done 2026-12-10]
**Depends on:** none. **Model:** Opus.

Plan 5's 5.1.

**An animation, not a recording** (owner, 2026-12-09): the demo is drawn from the window itself, the mock driven by the browser driver through the story (a clip that is too large, two drags of the handles, Compress, the result), captured frame by frame headlessly, so no one records a screen and no real Discord server shows. Its last beat, the clip arriving in a chat, is drawn as the site's `PayoffStory` chat is: the site's palette and fonts, never Discord's look. If a real Discord moment proves needed, the owner offers a throwaway server; ask first.

**Built:**
- **Two cuts, each compressed with Sub20 itself** (`cargo run -p sub20-core --example compress`):
  - a looping, silent clip for the site's hero, with `window.webp` as its poster;
  - one for the top of the README. Check what GitHub plays inline from a repository path before choosing between a GIF and a video.
- **Reduced motion** shows the poster only.
- **The hero's LCP** stays the poster, so Lighthouse on a phone stays 95 or more.
- **Taste:** three candidates on the dev site, chosen with `?demo=1`, `?demo=2` and `?demo=3`. The pick stays and the others go in this task.
- **The site's screenshots** are checked against the window as it is now. They are retaken only where they differ.

**Acceptance.**
- **Automated:**
  - the site's gate;
  - `perf.mjs` within its budget;
  - Lighthouse on a phone at 95 or more;
  - a check that reduced motion plays nothing.
- **Manual:** one taste step, about 3 minutes: the hero's candidates on a computer and a phone, and the demo's picture by eye.

**Built:** `scripts/demo/`: `capture.mts` drives the mock through the story with the e2e harness (the game clip alone, start handle in by 17%, end handle back by 21%, Compress, the result's filmstrip, Copy) and draws the chat with `chat.html`; `cut.mts` composed three candidates at 30 fps and compressed each with the `compress` example on `h264_nvenc` (wide 1920×720 under 1.2 MB, 964 KiB; narrow 700×750 under 0.7 MB, 644 KiB; 15.1 s each); `check-hero.mts` is the reduced-motion check. Decisions:
- **Frames:** Playwright's fake clock, stepped 1/30 s with a 2× screenshot after each step, so the mock's encode, the pointer and the frames keep one pace however long a screenshot takes (499 frames a layout, about a minute). The CDP screencast and `Page.captureScreenshot` from a session of our own came back at 1× whatever the device scale, and virtual time hung once a second session set the scale.
- **The pointer** is drawn in the page (an SVG arrow following the mouse's events), since a headless browser draws none, and glides off Compress once it is clicked, so it doesn't rest on Cancel all.
- **The chat** is the site's own: `chat.html` links the site's CSS and fonts, reads the palette from `Base.astro`'s inline `:root`, and draws the `payoff__chat` markup with the result's real name, size and thumbnail. Its arrival runs on the page's clock too.
- **Phones get a narrow cut** (560×600, the narrow screenshot's layout), chosen by the same 639px the hero's `Shot` uses; a phone fetches only it (644 KiB). Across 639px (a phone turned) the other cut takes over, the screenshot showing until it plays. On a phone the video gets the screenshot's second mask too, so the clip strip stays hidden where the frame cuts the window.
- **The video joins after `load` and 700 ms**, the hero's entrance, never under reduced motion or Save-Data, fades in once it plays, stops off screen, and its pause button (the kit's `.loop-pause`) is added once it plays. The button sits in the drawn dock's gap, not the kit's corner, where it lay on the drawn Compress (checked on every frame of all three candidates and at 1440×900, 1280×720, 768×1024 and 390×844).
- **The README gets a GIF** (`docs/demo.gif`, 880px, 15 fps, 128 colours, 1.9 MB) made from Sub20's MP4: GitHub's renderer (`gh api markdown`) strips `<video>` and draws a repository `.mp4` as a broken image, and marks a GIF as an animated image with its own pause.
- **Candidates 2 and 3** (a camera moving in on the handles and the result; the chat over the dimmed window) were served from a git-ignored folder under `astro dev` for the taste step, then removed with their code in `cut.mts`, `capture.mts`, `chat.html` and the hero's `?demo` switch, so the scripts make only the pick.
- **Screenshots:** `window.webp` and `window-narrow.webp` are now the game clip alone (the video's first frame, so the switch is invisible); `watch.webp` and `watch-narrow.webp` were retaken for History's new Pause link, and `phone.webp` for the clip list's checkboxes, at their old sizes. `size`, `mix`, `running`, `done` and `plan` match the window and stay. `share.jpg` still shows the drone window; it isn't wrong, so it stays.
- **Checks** (`BASE=/` build): `check-hero.mts` 16 of 16 (no video added or fetched under reduced motion on a computer or a phone; the right cut plays, the screenshot stays the largest paint, the pause button stops it, the other cut plays across 639px); `perf.mjs` 0 FAIL, the same 3 WARN as before, 1256 KiB on a computer and 910 KiB on a phone; copy-lint 0 FAIL; `consistency.mjs --quick` the same FAILs as the build before it at all five widths (13 at 1440, the waived and the known `#download` grid ones), one new WARN at 820×1180 (the hero 38% empty, the portrait-tablet layout); the gate is off (no taste build active since the owner set it aside, November 2026); Lighthouse on a phone 96 on four runs out of four (95 or more), LCP 2.63 s, still the narrow screenshot; `npm run e2e` 73 of 73 and `npm run check` pass.

**Manual check** (owner, 2026-12-10): `P4-T5 taste: 1`, candidate 1, the whole window and a cross-fade into the chat. Step 1 (the computer) and step 3 (the picture by eye) passed. Step 2 (the phone) was not run, waived by the owner: the phone can't reach this machine (CGNAT).

### P4-T6: Real numbers, quotes and visits on the site
**Depends on:** P3-T7, P4-T5. **Model:** Opus.

**It doesn't hold 1.0** (owner, 2026-12-21). If P3-T7 closes on 10 January 2027 with nothing to quote, this closes with "none given".

Plan 5's 5.2 and 5.5. **Visits: none** (owner, 2026-12-09): the site keeps no analytics; GitHub's download counts (T4's `npm run stats`) are the measure. The counter half below is not built. **Needs Phase 3:** the testers' sizes before and after, and their words, with permission (plan 3's "ask each").

**Numbers and quotes:** shown on the home page where it can carry them. None invented. If there are none, the page stays as it is, and this half closes with "none given".

**Visits, by the owner's choice:**
- **GoatCounter or Cloudflare Web Analytics:**
  - on the site's pages only, never under `/app` and never in the desktop app;
  - no cookies, no banner;
  - the privacy page says what is counted.
- **Or nothing:** the privacy page says so.

A counter reverses CLAUDE.md's "No analytics, cookies or third-party requests" for the site. The report gives the Main Agent that line, and the app's "no telemetry" rule is untouched.

**Acceptance.**
- **Automated:**
  - over the built site, no page under `/app` and no app bundle carries the counter;
  - a headless visit sets no cookie;
  - the privacy page names what is counted.
- **Manual:** none.

### P4-T7: Release 1.0.0, and its sitting
**Depends on:** P3-T7, P6-T8, P6-T9. **Model:** Opus. **Planned for 12 January 2027.**

Plan 5's 5.6, the way plan 2 released 0.9.0. Phase 4's Depends on holds: no open crash, over-limit or lost-file bug.

**Before the tag:**
1. **The changelog:** `[Unreleased]` becomes `## [1.0.0]`, written for people who use the app.
2. **The version:** `npm run set-version -- 1.0.0`.
3. **A read against the app as released:** every guide, the compare page, the privacy page and `docs/testing.md`. Each guide's `GUIDES.checked` date moves only after it has been read.
4. **If SignPath has granted** (P3-T8's "after the grant"):
   - the required credit on the policy and download pages;
   - the SmartScreen text in the README, `SmartScreenNote.astro` and `docs/testing.md`;
   - `guide()`'s "isn't code-signed yet" line in `collect-release.mjs`.

   **If not**, all of these stay as they are and say nothing new.
5. **The notes say Linux is untested,** as the README does (P6-T7).
6. **Push, CI, then the dry run of `release.yml` by hand.** The dry run's `latest.json` has every key, each with a signature.

**The tag and after** (the owner's):
- **The owner tags `v1.0.0`.** The agent then reads the draft:
  - the notes open with the table, and the sizes are right;
  - every file is attached;
  - one `SHA256SUMS.txt` line is checked by hand;
  - `latest.json` points at this release.
- **The owner publishes.** The site follows: plan 2's 2.8 found that the Pages deploy refuses a tag, so the agent adds a `v*` tag rule to the `github-pages` environment before the tag (owner, 2026-12-09: tags, not a run by hand).
- **The agent checks the live site:** `download/` lists 1.0.0, and each link answers.

**The sitting** (hardware and OS, about 8 minutes):
1. **The update from the tray** (moved from P0-T8). With Check for updates and Keep watching on:
   - start Sub20 from the Start menu;
   - close the window;
   - choose Update to 1.0.0 in the tray.

   **Pass:** it comes back in the tray with no window, and Copy diagnostics says 1.0.0. **Failure:** it doesn't come back, comes back with a window, or comes back at the old version.
2. **If signed:** download the installer from the release page in a browser and run it. **Pass:** Windows names SignPath Foundation as the publisher. **Failure:** it says "Unknown publisher". If 1.0.0 is the first signed release, this is the step P3-T8 left for this phase.

The AppImage's update is unchecked: the Arch sitting was skipped.

**Acceptance.**
- **Automated:** CI and the dry run; the read of the draft; the live site's links.
- **Manual:** the sitting. **Blocks:** the posts. A failure becomes a fix and 1.0.1 before T3's calendar starts.

### P4-T8: The design round: polish the site [done 2026-12-23]
**Depends on:** P4-T2, P4-T5. **Model:** Opus.

**Rewritten 2026-12-23** (owner: "polishing the website"): it runs now, without P4-T6's numbers, and doesn't use the old gate, whose scripts are gone from this machine.

**Look first, then fix.** Four critique rounds shaped the home page in November, and `CLAUDE.md`'s "Site decisions" holds what was settled. So this finishes the page; it doesn't redesign it.
- **An Impeccable critique** of the home page, the download page, one guide, the compare page and the write-up (`/exact-file-size/`), at 1440, 1024, 768 and 390 wide, in both states of the download list, with and without JavaScript, and as a phone, a Mac and a Windows computer (`data-os`, `data-lite`).
- **Measures in the gate's place:** the build; axe on every page; Lighthouse on a phone for the home page, a guide and the write-up (November: 95 and 97); every internal link; no page wider than its screen from 320 to 2560.
- **Fix what is wrong or unfinished:** broken or cramped layouts, text that is hard to read or to scan, unclear next steps, uneven spacing, slow or missing pictures, states nobody drew (focus, hover, reduced motion, printing), and the changelog page's two `h1`s (backlog).
- **Don't change** the hero's composition, the palette, the fonts, the demo the owner picked, or a waived finding. If one of these deserves a change, say so in the report with a picture.
- **Words:** nothing invented, and every claim as the app does it today. `GUIDES.checked` moves only for a guide read against the app.

**Acceptance.**
- **Automated:** the measures above, before and after, in the `Built:` line; no measure gets worse.
- **Manual:** none. Before and after pictures of what changed go to the owner with the report.

**Built:** 2026-12-23. An Impeccable critique (a design review and its detector, apart from each other) and 190 pictures of the old build gave one ranked list; the hero is the same pixel for pixel in seven views.
- **Text pages:** a heading stands nearer its own text than the text before it (on a computer 64px over and 16px under a section's; a heavier rule had put 24px on both sides); links have one underline, not two; tables are as wide as what they hold; a size keeps its unit on its line; the guide cards answer the pointer, and the index lays its five out as three and two, or below 1024px as one list.
- **Next steps:** `/download/` opens with the visitor's own file under its lead, the same button and note as the hero's, and says where the desktop app doesn't run that Lite does. There the home page's list is called "Windows and Linux downloads", since no system had been offered before "Other systems".
- **Phones:** the comparison is a short list per question instead of five columns cut off at the edge; the FFmpeg command wraps between its options; link lines sit under their words, not 10px below.
- **Home:** six app pictures (plan, done, running, mix and their narrow ones) were in Segoe UI, taken before the app's font had loaded, and were taken again from the mock, saying the same, at the same sizes but for the plan (756px wide, not 800: cut at its first letter, so it starts under the step's words) and the narrow running one (4px shorter). Lite's phone picture was taken again without the History button P5-T1 removed. The features no longer leave 133px of empty ground on a tablet, and wrapped guide links keep their arrows.
- **Printing** had no styles: pale text, and the bar over each page's first lines. Now dark on white, without the bar, the close or the buttons.
- **Changelog page:** one `h1`, and no empty "Unreleased" right after a release.

| Measure | Before | After |
|---|---|---|
| Build | 13 pages | 13 pages |
| axe, 70 runs over 13 pages | 4 violations | 0 |
| Pages wider than the screen, 1,508 checks from 320 to 2560 | 0 | 0 |
| Internal links, 32 | 0 broken | 0 broken |
| Pages without exactly one `h1` | 1 | 0 |
| Lighthouse on a phone, median, the builds in turn: home, 15 runs | 100 (99 to 100) | 99 (98 to 100) |
| the guide, 21 runs | 97 | 98 |
| the write-up, 21 runs | 99 | 99 |

A set of 5 moved up to 4 points either way on the text pages (the write-up went 99 to 100 in one and 99 to 96 in the next), so those two were run again. Home's point is blocking time, 26 ms to 64 ms; its largest paint is the same (1.66 s). Loading it at a quarter speed 15 times, and with each build's CSS under the other's page, showed no added work, so its cause isn't known. Accessibility, best practices and search were 100 in every Lighthouse run. `scripts/demo/check-hero.mts` passes. Left over: the backlog's "From the site's design round".

### P4-T9: Issue #2: the number and path helpers' tests [done 2026-12-09]
**Depends on:** none. **Model:** Sonnet.

GitHub issue #2 (a `good first issue`), taken into the plan by the owner (2026-12-09) after forsakenhug's comment. Add tests to `src/lib/format.test.ts` for `plain`, `sizeParts`, `sizeName`, `megabytes`, `bitrate`, `resolution`, `plural`, `baseName`, `folderOf` and `engineOf`, as the issue lists, and pin today's behaviour where it reads oddly instead of changing it: `sizeParts` shows GB only at whole multiples of 1024 MB while `megabytes` switches at 1000 MB, and `folderOf('clip.mp4')` returns the name itself (no caller passes a bare name; a `shortcut:` comment says so). Credit forsakenhug's findings in the commit body, and close the issue with `Closes #2`. If a pull request for #2 arrives first, review it against this brief instead.

**Acceptance.** Automated: the tests, under `npm run check`. Manual: none.

**Built:** 2026-12-09. 16 tests in `src/lib/format.test.ts` for the ten helpers; each pins today's behaviour and none changes a function. Pinned oddities: `sizeParts` says GB only at whole multiples of 1024 MB while `megabytes` says GB from 1000 MB; `folderOf` returns a bare name or a root file unchanged; `bitrate(999.6)` reads "1000 kbps"; `baseName` of a path ending in a slash is empty. `folderOf` has no caller today (the review's grep), so its `shortcut:` comment says nothing calls it rather than that callers pass absolute paths. No pull request for #2 arrived first, and nothing was posted on the issue.

---

## Open questions
Answered by the owner, 2026-12-09:
- **The address:** no; T1 dropped.
- **SignPath:** 1.0 ships unsigned; the owner can't yet show the use SignPath asks for. Signing comes in a 1.0.x if granted.
- **Visits:** none (see T6).
- **`docs/launch/`:** committed.
- **The demo (T5):** an animation drawn from the window, not a recording.
- **Testers:** no numbers or quotes yet (T6 waits).
- **The routine (T4):** promise issues answered in two days for a month, a public GitHub Project and five `good first issue`s; no release cadence. A worker may open the issues with `gh`; the Project is created on the owner's word.
- **The site after a release (T7):** a `v*` tag rule on `github-pages`.
- **The phone videos (T3):** dropped while Lite's gate is open.
- **Intel and AMD:** the posts say only NVIDIA was tried, and that the CPU takes over when an encoder fails.
