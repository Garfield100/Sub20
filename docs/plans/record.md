# The record: built and measured so far

What was done before the plans were split (13 November 2026), with the
numbers worth keeping. `CLAUDE.md` says how each thing works; this file
says that it was done, how it was checked, and what was measured. New
measurements from the plans are added at the end of their section.

## Settled first

- **Licence: MIT** (12 November 2026). It used to declare CC BY-NC 4.0,
  which isn't an open-source licence and keeps package managers away. No
  permission was needed: what Sub20 shares with the project that inspired
  it is functional only, and an 8-word overlap check found no shared prose
  or code. The bundled FFmpeg (GPL) ships as a separate program beside the
  app, with its licence and its source.
- **Discord's free limit: 20 MiB** (20,971,520 bytes). On 12 November 2026
  a free account uploaded a file of 20,971,000 bytes and refused one of
  20,972,000. The Nitro figures have not been checked the same way.
- **AV1 plays in Discord's chat** (owner's test, November 2026). HEVC
  didn't, in that test. A later test (15 November 2026) on a Windows
  computer played all three, and on a phone H.264 and HEVC but not AV1.
- **The updater key** was made on 12 November 2026, backed up by the
  owner, and added to GitHub as `TAURI_SIGNING_PRIVATE_KEY`.
- **No code signing, no Intel Macs** (owner, November 2026).

## The desktop app

Built, and how far each was checked:

| What | Checked |
| --- | --- |
| Several sound tracks mixed into one | e2e test (a silent "game" track and a tone "mic" track); not yet on a real OBS or NVIDIA recording |
| HDR tone-mapped to SDR | A generated PQ clip: saturation 87 against the SDR original's 114; untreated it was 23 |
| Watch shortcuts for the NVIDIA app and Xbox Game Bar | Mock backend only |
| The watch made visible (title bar, History, notices, the pile at launch) | Mock backend (`?watch`, `?watch=pile`), both schemes; notices unit-tested only |
| Leave a clip out of Compress | Mock backend, both schemes |
| FFmpeg bundled, built by Sub20 with its source published | Release dry run; installed and used on Windows by the owner |
| "Download FFmpeg" on the download without it | Mock backend only |
| Auto-update, one key per kind of install (ten keys) | Dry run: `latest.json` has all ten, each with its own signature; no real update yet |
| "Open with" and "Compress with Sub20" | Open with, one video, on Windows (owner). 20 clips launched one process each in random order all arrived in name order (release build) |
| Quit question, Copy diagnostics, crash log | Windows release test copy: quit and diagnostics work (5,275 characters, home folder as `~`); a crash not tried |
| Clear messages for a full disk, a read-only folder, a vanished or corrupt file | Tests; disk full by unit test only |
| Accessibility (keyboard, labels, contrast, reduced motion) | Audited on the mock backend, both schemes; no screen reader yet |
| The last options remembered; filmstrips one frame at a time; the About line | Built and checked on the mock backend |

### Real clips

- **NVIDIA app:** nine of the owner's clips over 20 MB (H.264 and AV1, SDR,
  one sound track, up to 1 min 40 s) all came out under 20 MB, at 88 to
  99.7% of the limit. `h264_nvenc` landed 17% and 6% over on two short AV1
  sources and the retry fixed both. A clip recorded at a nominal 240 fps
  averaging 60 kept 60 fps.
- **More NVIDIA app clips, desktop engine (14 November 2026):** an HEVC
  2560x1600 clip (28.6 s) came out at 18.37 MB for 20 and 8.49 MB for 10;
  a 30 s 1080p60 recording of 218 MB at 19.29 MB; Black Myth: Wukong
  recordings of 2 min 20 s (740 MB) at 18.86 MB, scaled to 1080p, and of
  2 min 49 s (902 MB) at 19.37 MB, scaled to 720p, softer but with the
  colours intact. All `h264_nvenc`, first try, 5 to 9 s each.
- **Sub20 Lite on the same machine's clips** (Edge 157 headless, GPU
  encoder, constant bitrate, 20 MB, 14 November 2026): 12 of 12 under on
  the first try, at 65.1 to 99.1% of the limit: eight 4.5 to 21 s clips
  from The Finals (AV1 and H.264, 1080p30 and 60), a 59 s AV1 aim-trainer
  clip, an 82 s AV1 clip and two 30 s 1080p60 recordings of 123 and
  218 MB. 93 s for all twelve. The 10 MB run of the HEVC clip landed at
  96.9%.
- **A generated 2-hour 4K file** (3.5 GB) came out at 491 MB for a 500 MB
  limit (1080p, `h264_nvenc`, 3.9% over on the first try, fixed by the
  retry) in 4.5 minutes. At 20 MB the plan is refused: "it holds 37 minutes
  at most".

### Memory and CPU (Windows 11, release build, 13 November 2026)

Sub20 and all its WebView2 processes summed, 30 s each:

| State | Processes | Working set | Private | CPU (one core) |
| --- | --- | --- | --- | --- |
| Idle, empty bench (from 8 s after launch) | 7 | 388 MB | 232 MB | 0.47% |
| Idle, 20 clips loaded | 8 | 475 MB | 270 MB | 0.05% |
| Minimised, 20 clips loaded | 8 | 473 MB | 268 MB | 0.05% |

Sub20's own process against WebView2's, in a release test copy:

| State | Sub20 CPU | Sub20 wake-ups/s | Sub20 file ops/s | WebView2 CPU |
| --- | --- | --- | --- | --- |
| Idle, watch off | 0.03–0.1% | 34 | 0 | 0.16–0.8% |
| Watch on 2,000 files, 5 s polls, before the fix | 2.58% | 45 | 3,749 | 0.21% |
| The same, after the fix | 0.23–0.26% | 57–100 | 13 | 0.6–3.1% |

- Sub20's own process is about 40 MB; the rest is WebView2. Minimising
  frees none of it, so running without a window means destroying the
  window (plan 7).
- The watch used to open every file on every poll. It now trusts the
  directory listing for files it has already handled.
- During a compress (a 20-minute 720p clip to 20 MB, 25 s on NVENC): Sub20
  0.3–0.5% of one core, FFmpeg about 6 cores, WebView2 53–59%, down to
  32–35% once the progress bars moved by transform instead of width.
- Adding and removing 20 clips five times: private memory 376, 384, 374,
  393, 381 MB. No growth.
- A network share was not measured.

### Closing the window (Windows 11, release test copy, 20 November 2026)

Plan 7's 7.1. A temporary change kept the process when the last window
closed and built the window again from its config on a second launch; it
was removed afterwards. Private bytes summed over the process and every
process under it, sampled every 3 s (30 s unless noted). The window was
closed with `WM_CLOSE`, as the close button or Alt+F4 sends.

| State | Processes | Private |
| --- | --- | --- |
| Open, 20 clips loaded (filmstrips made) | 8 | 261 MB |
| Closed, after the 20 clips | 1 | 8 MB |
| Reopened, empty bench, cycles 1 to 5 (6 s each) | 7 | 213–243 MB |
| Closed after each cycle (6 s each) | 1 | 8–9 MB |
| Closed after five cycles | 1 | 8 MB |
| An empty Tauri window (same Tauri, same machine) | 7 | 156 MB |

- **WebView2 exits with the window:** all its processes are gone within
  15 seconds of closing, and five cycles leave nothing behind.
- **Sub20's own process is 8 MB private.** The "about 40 MB" above was
  not private bytes; with no window the whole of Sub20 is that one
  process, far under plan 7's 100 MB.
- **WebView2's own floor is about 156 MB**, so Sub20's window adds about
  60–90 MB to it on an empty bench and about 105 MB with 20 clips.
- Not measured here: CPU, and a watch running (both 7.10, below).

### In the tray with a watch on (Windows 11, release test copy, 22 November 2026)

Plan 7's 7.10. A release build (`tauri build --no-bundle`) under the test
identifier, started with `--tray` (7.9), watching a folder of 2,000
one-second clips (all already there, so the watch baselined them and then
checked the listing every 5 s), bench empty. Private bytes summed over
the process and every process under it, sampled every 3 s for 60 s; CPU
from the processes' total processor time over the same 60 s, as a share
of one core. The window was opened by a second plain launch and closed
with `WM_CLOSE`, 6 s open each time.

| State | Processes | Private | CPU (one core) |
| --- | --- | --- | --- |
| Started in the tray (from 30 s after start) | 1 | 6–7 MB | 0.03% |
| Window open, six times | 7 | 214–245 MB | not measured |
| Closed, after one open | 1 | 8–9 MB | 0.07% |
| Closed, after six opens | 1 | 9–10 MB | 0.08% |
| The same, four more 30 s windows | 1 | 10 MB | 0.05–0.21% |

- **Within the budget** of 100 MB and 0.5% of one core: a tenth of the
  memory and under half the CPU.
- The watch made about 12 file operations a second (13 after the fix of
  13 November), so it was scanning; no file was opened (0 reads).
- Memory grew by about 1 MB per window cycle (7, then 9, then 10 MB) and
  wasn't watched for longer; 7.1 measured 8 MB after five cycles.
- The copy ran from Claude's side, inside the Claude app's package, where
  file and registry writes can be virtualized; that doesn't change what a
  process uses.

### Performance (P1-T2, Windows 11, 8 December 2026)

The owner's machine: RTX 5070 Ti laptop GPU, FFmpeg 9.0.2 from Scoop (a shim). The window ran as a release test copy under `io.github.y4dd.sub20.test`, with update checks off and history off. Each number is one run unless it says otherwise. The findings and their ranking are in [`docs/critique/performance.md`](../critique/performance.md).

**How to rerun:**

- **Clips:** `node scripts/perf/clips.mjs` makes them in `%LOCALAPPDATA%\sub20-perf\clips`:
  - `game.mp4`: 60 s, 1080p60, moving noise and a tone, 491 MB;
  - `one.mp4`: 10 s, 720p30;
  - 200 copies of `one.mp4` for the drops.
- **Engine:** `node scripts/cargo.mjs run --release -p sub20-core --example perf -- [--mb 20] [--runs 3] FILE`. It times the encoder test, then for each working encoder one plain FFmpeg run of the engine's first-attempt command and one engine job.
- **Window:** `node scripts/perf/window.mjs [--clips DIR] [--clip NAME] [--only …]`. Its header gives the test copy's build recipe.

**Engine against plain FFmpeg, 20 MB** (run 20:03–20:14 with nothing else encoding; `perf.rs` warms the engine's encoder test first, as the app does at startup). "Planned" is the planner's picture and video bitrate. "Plain" is FFmpeg alone with the engine's first-attempt flags, run just before the engine's job. "Sub20" is the whole job: probe, plan, retries, saving. "Over" is each attempt's miss before a retry, and "retried at" the bitrate it retried with.

| Clip | Encoder | Planned | Plain | Sub20 | Tries | Result | Over, retried at |
| --- | --- | --- | --- | --- | --- | --- | --- |
| The Finals (1728×1080, 60 fps, 30 s, 218 MB, about 60 Mbps) | `h264_nvenc` | 1728×1080, 5258 kbps | 3.27 s | 3.30 s | 1 | 19.79 MB | |
| | `libx264` | same | 5.68 s | 11.61 s | 2 | 19.43 MB | 2.4%, 4980 kbps |
| | `hevc_nvenc` | same | 3.38 s | 6.71 s | 2 | 19.71 MB | 3.9%, 4909 kbps |
| | `libx265` | same | 16.93 s | 33.22 s | 2 | 19.44 MB | 6.4%, 4794 kbps |
| | `av1_nvenc` | same | 3.51 s | 6.87 s | 2 | 19.74 MB | 3.8%, 4914 kbps |
| | `libsvtav1` | same | 8.89 s | 9.04 s | 1 | 19.14 MB | |
| Wukong (2560×1600, 30 fps, 2 min 20 s, 740 MB) | `h264_nvenc` | 1728×1080, 1041 kbps | 6.73 s | 7.03 s | 1 | 18.89 MB | |
| | `libx264` | same | 15.53 s | 15.87 s | 1 | 19.19 MB | |
| | `hevc_nvenc` | same | 7.40 s | 21.98 s | 3 | 19.45 MB | 5.9%, 952; 0.1%, 922 kbps |
| | `libx265` | same | 32.42 s | 32.81 s | 1 | 19.78 MB | |
| | `av1_nvenc` | 2304×1440, 1041 kbps | 12.56 s | 54.85 s | 3, the last on `libsvtav1` | 13.80 MB | 6.6%, 941 kbps; 6.4%, then the CPU |
| | `libsvtav1` | 2304×1440, 1041 kbps | 30.51 s | 30.67 s | 1 | 13.79 MB | |
| `game.mp4` | `h264_nvenc` | 1920×1080, 2603 kbps | 5.98 s | 22.23 s | 3, the last on `libx264` | 19.45 MB | 1.5%, 2488 kbps; 1.5%, then the CPU |
| | `libx264` | same | 10.60 s | 10.87 s | 1 | 19.48 MB | |
| | `hevc_nvenc` | same | 6.87 s | 13.65 s | 2 | 19.37 MB | 6.8%, 2363 kbps |
| | `libx265` | same | 15.95 s | 16.88 s | 1 | 19.71 MB | |
| | `av1_nvenc` | same | 6.63 s | 13.14 s | 2 | 19.31 MB | 7.0%, 2358 kbps |
| | `libsvtav1` | same | 15.52 s | 16.13 s | 1 | 19.45 MB | |

An earlier run (19:00–19:40, without the warm-up, so each clip's first job included the 2 s encoder test) gave the same tries, sizes and misses, and GPU times within a few percent. CPU encoding was 7 to 25% slower then (libx265 on The Finals: 20.91 and 41.65 s), for a reason not known.

- **Encoder test:** `hardware::detect` took 1.83 to 2.11 s (six runs). It found these encoders working: `h264_nvenc`, `libx264`, `hevc_nvenc`, `libx265`, `av1_nvenc`, `libsvtav1` and `libaom-av1`.
- **Floor test, with the `compress` example:**
  - `av1_nvenc` on Wukong at 10 MB (1152×720): 8.0% over at 457 kbps, then 397 kbps gave a file 11% smaller, 96.0% of the limit, in 15.3 s.
  - The same at 40 MB (2304×1440): 4.9% over, then 98.9%, in 27.1 s.
  - `h264_nvenc` on `game.mp4` at 10 MB (720p): 95.9% on the first try, in 6.7 s.
  - So the stuck retries at 20 MB were floors at the planned picture size, not an encoder ignoring its bitrate.

**The window (release test copy).** CPU is a share of one core and memory is private bytes, both summed per group. WebView2 is 7 processes; Sub20 is its own process.

| State | Sub20 | WebView2 | FFmpeg |
| --- | --- | --- | --- |
| Launch to a usable window, three runs (WebView2's DevTools attached at 0.46 to 0.73 s) | 0.70, 1.05, 1.27 s | | |
| Idle, empty bench, 30 s from 8 s after the window was usable | 0%, 7 MB | 0.41%, 214 MB | |
| 30 clips (10 s, 720p) as arguments: listed / all filmstrips (two runs) | 3.5, 4.0 s / 22.6, 19.6 s after launch | | |
| Settled, 30 s, with 30 clips (two runs) | 0%, 8 MB | 0.15%, 323–330 MB | |
| 200 clips: listed / all filmstrips | 16.6 s / 126.7 s after launch | | |
| Settled, 30 s, with 200 clips | 0%, 11 MB | 0%, 332 MB | |
| One clip shown, 20 s: `one.mp4` | 0%, 7 MB | 0.23%, 397 MB | |
| One clip shown, 20 s: The Finals 11.13 recording | 0.15%, 7 MB | 1.21%, 609 MB | |
| One clip shown, 20 s: `game.mp4` | 0.23%, 7 MB | 0.83%, 561 MB | |
| One clip shown, 20 s: `game.mp4` after ten seeks | 0%, 7 MB | 0.38%, 800 MB | |
| Compressing `game.mp4`, 20 s from the first percent (two runs) | 0.07–0.15%, 7 MB | 25–29%, 591–735 MB | 597%, 1,277 MB |

- **What "listed" and "all filmstrips" mean:** "listed" is every clip's row in the list. "All filmstrips" is every row's picture in, which is its filmstrip's middle frame, so the last strips' other frames can come a little later. The first run's counts also took in the stage's plan rows, so its "listed" could fire a few rows early. The second run counts the list's rows only.
- **Filmstrips:** one cold filmstrip took 1.23 s for `one.mp4` (12 frames), 1.47 s for The Finals (14 frames) and 1.60 to 1.93 s for `game.mp4` (12 frames, three runs).
- **Preview seeks:** ten far seeks across `game.mp4`, which has a keyframe every 2 s, out of order.
  - First run, at fixed seconds: 10 to 571 ms, median 267 ms.
  - Second run, at fractions of its length: 26 to 729 ms, median 312 ms.
  - The upper of the two middle values is given as the median.
- **The compressing sample** spans `game.mp4`'s two NVENC tries and its fallback to libx264, so it mixes GPU and CPU encoding.
- **Leftover process:** after the runs one FFmpeg was left over: the `libaom-av1` encoder test, at 0 CPU and with no parent. It was probably from a test copy that `window.mjs` closed with `taskkill /T /F` during its startup encoder test. It was stopped by hand. Whether the app itself can leave one isn't known.

### The preview's preload (P2-T8, Windows 11, 9 December 2026)

Two release test copies built from the same commit under `io.github.y4dd.sub20.test`, the only difference being both players' `preload` (`auto` before, `metadata` after). Each took `node scripts/perf/window.mjs --only preview` on `game.mp4` twice, alternating, on a machine kept quiet (no other builds or encodes). WebView2's private memory, summed over its processes, in a 20 s sample 3 s after the filmstrip was in, and again after ten far seeks:

| | `preload="auto"` (two runs) | `preload="metadata"` (two runs) |
| --- | --- | --- |
| `game.mp4` shown | 616, 606 MB | 470, 478 MB |
| After ten seeks | 732, 716 MB | 685, 696 MB |
| Seek median / slowest | 262 / 724 ms, 264 / 734 ms | 204 / 472 ms, 198 / 457 ms |
| Plays (muted, 2 s) | yes | yes |

- **Memory:** about 135 MB less while a clip is shown and untouched, the usual case beside a game. After seeks the gap narrows to about 35 MB: each seek buffers around where it lands either way.
- **Seeks:** faster with `metadata`, mostly the far ones (600 to 730 ms before, under 480 ms after), probably because nothing is still downloading ahead of the old position when a seek lands. Sub20's own process stayed at 6 to 7 MB.
- **Against P1-T2's figures** (561 MB shown, 800 MB after seeks): this `auto` run read 610 MB shown and 725 MB after seeks, so the machine's state moves these numbers by about 50 to 75 MB between days. Compare within one table.
- **Not tried:** unloading the video when it sits idle would release more, but it would put a reload in front of the next seek or play, which the task ruled out.

### First tries per encoder (side job for `performance.md` 4, Windows 11, 8 December 2026)

What each encoder's first attempt weighs, as a share of the target, before any retry. Same machine and FFmpeg as P1-T2. Each figure is one encode: the engine's first-attempt command run as plain FFmpeg, through `perf --first-try`, at Sub20's default options. It runs no retries, so it measures the planner's bitrate against what each encoder makes of it. It matches P1-T2's engine runs to within 0.3 points where both exist (libx264 on The Finals 11.13 at 20 MB: 2.7% over here, 2.4% there), so the engine's own first attempt can differ slightly.

**How to rerun:** `node scripts/cargo.mjs run --release -p sub20-core --example perf -- --mb 20 --runs 1 --first-try FILE`, for each clip at 10, 20 and 50 MB where the source is at least 1.5 times the target.

**Clips:**
- The owner's recordings, read only. P1-T2 used the first two:
  - The Finals 11.13: 1728×1080, 60 fps, 30 s, 218 MB.
  - Wukong: 2560×1600, 30 fps, 2 min 20 s, 740 MB.
  - The Finals 11.11: 1728×1080, 60 fps, 30 s, 123 MB.
  - How to Fish: 2560×1600, 30 fps, 2 min, 589 MB.
  - Desktop recording: 1728×1080, 60 fps, 30 s, 218 MB.
  - Slay the Spire 2: 1728×1080, 30 fps, 82 s, 89 MB.
  - Aim trainer: 1706×1066, 30 fps, 59 s, 65 MB; 10 and 20 MB only.
- Generated:
  - `game.mp4` from `scripts/perf/clips.mjs`;
  - `calm.mp4`, made by hand: `ffmpeg -f lavfi -i testsrc2=s=1920x1080:r=30:d=60 -f lavfi -i sine=frequency=440:duration=60 -c:v libx264 -preset ultrafast -crf 16 -pix_fmt yuv420p -c:a aac -b:a 160k -shortest calm.mp4`.
- That makes 26 clip-and-size cases per encoder. `one.mp4` is under every target.

**Summary, 26 first tries each.** Bold in the table below is over the target. A miss costs a second encode on that encoder, or a fall to the CPU.

| Encoder | Over | Smallest | Quartiles (lower, median, upper) | Largest |
| --- | --- | --- | --- | --- |
| `h264_nvenc` | 5 of 26 | 88.0% | 93.9, 96.4, 99.7% | 106.6% |
| `libx264` | 3 of 26 | 90.4% | 94.9, 96.0, 97.7% | 103.5% |
| `hevc_nvenc` | 20 of 26 | 68.0% | 100.5, 102.5, 105.0% | 109.7% |
| `libx265` | 5 of 26 | 89.9% | 96.0, 98.5, 99.7% | 106.6% |
| `av1_nvenc` | 19 of 26 | 96.3% | 100.0, 101.8, 105.7% | 115.7% |
| `libsvtav1` | 0 of 26 | 59.7% | 74.4, 94.8, 97.2% | 98.8% |

- **The CPU encoders miss mostly on one clip, by 2.7 to 6.6%.**
  - libx264's three misses are all on The Finals 11.13, at 102.7 to 103.5%.
  - libx265 misses that clip at every size (106.2 to 106.6%). Its two other misses are 100.1%.
  - That clip is over on four or five of the six encoders at each size. Its sibling, The Finals 11.11, lands at 88 to 99% on all six.
- **NVENC's HEVC and AV1 miss most of the time, by 0.2 to 9.7%,** with How to Fish's 2304×1440 plan on `av1_nvenc` at 115.7%. Once `hevc_nvenc` landed far under instead: 68.0% on the aim trainer at 20 MB.
- **H.264 on NVENC misses 5 times in 26.** The misses are spread over clips: up to 3% over, and 6.6% on the calm generated clip at 10 MB.
- **SVT-AV1 never misses, but sometimes lands far under:**
  - 66 to 69% on the two 2560×1600 recordings at 20 and 50 MB, planned at 2304×1440 and 2560×1600;
  - 60 to 69% on the aim trainer at both sizes and on `game.mp4` at 10 MB.
  - That is quality given away, not a retry. Since changed: "SVT-AV1 held to its bitrate" below.
- **The "Picture" column is the H.264 plan.** HEVC and AV1 sometimes plan a larger picture at the same bitrate, for example 2304×1440 against 1728×1080 on How to Fish at 20 MB.

| Clip | MB | Picture (H.264) | `h264_nvenc` | `libx264` | `hevc_nvenc` | `libx265` | `av1_nvenc` | `libsvtav1` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| The Finals 11.13 | 10 | 1728x1080 | **101.5** | **103.5** | **105.0** | **106.2** | **106.0** | 91.7 |
| The Finals 11.13 | 20 | 1728x1080 | 99.0 | **102.7** | **103.9** | **106.4** | **103.8** | 96.4 |
| The Finals 11.13 | 50 | 1728x1080 | **103.0** | **102.7** | **103.5** | **106.6** | **103.0** | 96.9 |
| Wukong | 10 | 1152x720 | 96.8 | 97.8 | **106.7** | **100.1** | **108.0** | 97.2 |
| Wukong | 20 | 1728x1080 | 94.4 | 95.9 | **105.9** | 98.9 | **106.6** | 68.9 |
| Wukong | 50 | 2560x1600 | 92.7 | 95.7 | **104.9** | 98.1 | **104.9** | 67.6 |
| The Finals 11.11 | 10 | 1728x1080 | 88.0 | 90.4 | 97.9 | 90.2 | 98.0 | 93.0 |
| The Finals 11.11 | 20 | 1728x1080 | 98.2 | 91.6 | 99.0 | 89.9 | 98.8 | 92.0 |
| The Finals 11.11 | 50 | 1728x1080 | 95.6 | 92.6 | 96.8 | 90.3 | 96.3 | 91.7 |
| How to Fish | 10 | 1152x720 | 95.0 | 95.1 | **102.2** | 95.8 | **103.2** | 93.8 |
| How to Fish | 20 | 1728x1080 | 93.2 | 92.4 | **107.7** | 93.1 | **115.7** | 68.8 |
| How to Fish | 50 | 2560x1600 | 90.3 | 91.8 | **100.5** | 90.9 | 99.6 | 65.7 |
| Desktop recording | 10 | 1728x1080 | 93.0 | 95.3 | **102.3** | 96.2 | **101.1** | 97.1 |
| Desktop recording | 20 | 1728x1080 | 95.6 | 96.0 | **100.8** | 96.0 | 100.0 | 96.1 |
| Desktop recording | 50 | 1728x1080 | 99.5 | 96.8 | 99.7 | 95.9 | 99.2 | 95.9 |
| Slay the Spire 2 | 10 | 1152x720 | 96.1 | 96.0 | **103.6** | **100.1** | **100.7** | 98.8 |
| Slay the Spire 2 | 20 | 1728x1080 | 99.8 | 94.3 | **104.3** | 99.7 | **103.5** | 98.1 |
| Slay the Spire 2 | 50 | 1728x1080 | **101.3** | 94.8 | **101.6** | 99.6 | **100.7** | 90.9 |
| Aim trainer | 10 | 1706x1066 | 93.7 | 98.2 | 91.3 | 99.9 | 98.9 | 68.8 |
| Aim trainer | 20 | 1706x1066 | 88.8 | 97.4 | 68.0 | 99.0 | **100.7** | 59.7 |
| `game.mp4` | 10 | 1280x720 | 95.9 | 98.2 | **109.7** | 99.1 | **109.5** | 68.4 |
| `game.mp4` | 20 | 1920x1080 | **101.5** | 97.4 | **106.8** | 98.5 | **107.0** | 97.2 |
| `game.mp4` | 50 | 1920x1080 | 97.8 | 97.9 | **101.6** | 98.3 | **101.3** | 97.7 |
| `calm.mp4` | 10 | 1920x1080 | **106.6** | 95.7 | **106.9** | 99.0 | **106.2** | 97.8 |
| `calm.mp4` | 20 | 1920x1080 | 97.9 | 96.3 | **102.7** | 98.4 | **102.3** | 97.3 |
| `calm.mp4` | 50 | 1920x1080 | 99.8 | 96.8 | **100.5** | 98.3 | **100.2** | 97.9 |

### A first aim per encoder, and a smaller picture before the CPU (P2-T2, Windows 11, 9 December 2026)

Same machine, FFmpeg and clips as the table above, with nothing else encoding.

**First tries after aiming 7% under the planned video bitrate** on `hevc_nvenc` and `av1_nvenc` (`plan::first_aim`), the same 26 cases through `perf --first-try`, which now applies the aim:

| Encoder | Over, before | Over, after | Quartiles after (lower, median, upper) | Smallest, largest after |
| --- | --- | --- | --- | --- |
| `hevc_nvenc` | 20 of 26 | 3 of 26 | 92.8, 96.2, 98.7% | 66.5, 107.7% |
| `av1_nvenc` | 19 of 26 | 4 of 26 | 93.4, 95.5, 98.4% | 89.8, 109.2% |

- The medians now sit beside libx264's (96.0%; 92.6% since its own aim, "A first aim for the CPU encoders" below).
- **Still over:**
  - `hevc_nvenc`: Wukong at 10 and 20 MB, and `game.mp4` at 10 MB;
  - `av1_nvenc`: those three, plus The Finals 11.13 at 10 MB (100.8%).
  - Each still takes a retry.

**Whole jobs through the engine** (`compress --encoder NAME`, `game.mp4`), before the change (the engine from `main` at the time) and after. Three runs each, interleaved; the times varied by under a second.

| Job | Before | After |
| --- | --- | --- |
| `hevc_nvenc`, 10 MB | 22.4 s, 3 tries, 97.3% | 15.7 s, 2 tries, 97.3% |
| `av1_nvenc`, 10 MB | 21.8 s, 3 tries, 97.8% | 15.2 s, 2 tries, 95.6% |
| `h264_nvenc`, 20 MB | 24.7 s, 3 tries, ends on libx264 at 1920×1080 | 18.2 s, 3 tries, ends on `h264_nvenc` at 1280×720 |

- **The floor case.** At 20 MB, `h264_nvenc` came out 1.5% over at 1080p, and its retry at a lower bitrate didn't shrink the file. Before, the job went to libx264. Now it tries the next smaller picture on the same encoder, at the bitrate the floored retry had, and lands there (95.4%).
- **Encoded by hand at one size down, before building it:**
  - `game.mp4` on `h264_nvenc` at 720p: landed in 10.4 s.
  - Wukong on `av1_nvenc`, forced to 2304×1440: floored as P1-T2 found, and went to libsvtav1, 60.7 s at 69.0% of the limit. One size down, at 1728×1080, it landed on the GPU in 16.7 s.
- **Wukong, with the aim.** With the aim, Wukong's AV1 job at 20 MB (planned at 2304×1440) no longer floors:
  - 968 kbps came out 8.6% over;
  - the retry at 839 kbps landed at 95.7%;
  - 27.0 s, all on the GPU.
  
  P1-T2's 941 kbps retry, 0.2% smaller, was a plateau between 941 and 1041 kbps, not the encoder's floor.
- **Not run:** a smaller picture that still misses and goes on to the CPU, which then encodes the planned picture. The unit tests cover that decision. A job that misses at every step now runs up to nine encodes, against six before.
- **The before runs:** they used `main`'s engine with this task's `compress` example, which plans for the codec of the encoder it is given, so both sides planned HEVC and AV1 as those codecs.

### A first aim for the CPU encoders (side job for `performance.md` 4, Windows 11, 9 December 2026)

Same machine, FFmpeg and 26 clip-and-size cases as "First tries per encoder", through `perf --first-try`, which applies `plan::first_aim`. Before is that table (8 December); after aims `libx264` 4% and `libx265` 3% under the planned video bitrate. Sizes only, one encode each.

| Encoder | Aim | Over, before | Over, after | Quartiles after (lower, median, upper) | Smallest, largest after |
| --- | --- | --- | --- | --- | --- |
| `libx264` | 4% under | 3 of 26 | 0 of 26 | 91.3, 92.6, 94.0% | 87.0, 99.7% |
| `libx265` | 3% under | 5 of 26 | 3 of 26 | 93.3, 95.7, 96.9% | 87.2, 103.5% |

- **Each case moved down by about the aim.** `libx264` came down 2.9 to 4.2 points, and `libx265` 2.3 to 3.1.
- **`libx264`'s misses were all The Finals 11.13** (102.7 to 103.5%). It now lands at 98.5 to 99.7%. Its median moved from 96.0% to 92.6%, 2.9 to 3.8 points under the GPU encoders as they now run (`av1_nvenc` 95.5% and `hevc_nvenc` 96.2% aimed, `h264_nvenc` 96.4% unaimed). That is the price of no second CPU encode on that kind of recording.
- **`libx265` still misses The Finals 11.13** at every size (103.1 to 103.5%). Bringing it under would take about 7%, and every other case would give that away. Its two misses at 100.1% (Wukong and Slay the Spire 2 at 10 MB) now land at 97.8 and 97.5%. About 1% would have cleared those two, but six more cases sat at 99.0 to 99.9%, within the 0.3 points engine runs differ from these, so 3% puts the cluster clear of the line.
- **Two-pass Max keeps no margin:** every figure here is single-pass, so the engine skips the aim when libx264 or libx265 run two passes.
- **SVT-AV1 keeps no margin.** It never missed, but it lands far under on some clips (60 to 69%); aiming over would risk misses. Since held to its bitrate another way: "SVT-AV1 held to its bitrate" below.

| Clip | MB | `libx264` before | after | `libx265` before | after |
| --- | --- | --- | --- | --- | --- |
| The Finals 11.13 | 10 | **103.5** | 99.7 | **106.2** | **103.1** |
| The Finals 11.13 | 20 | **102.7** | 98.5 | **106.4** | **103.3** |
| The Finals 11.13 | 50 | **102.7** | 98.6 | **106.6** | **103.5** |
| Wukong | 10 | 97.8 | 94.9 | **100.1** | 97.8 |
| Wukong | 20 | 95.9 | 92.6 | 98.9 | 96.3 |
| Wukong | 50 | 95.7 | 92.2 | 98.1 | 95.3 |
| The Finals 11.11 | 10 | 90.4 | 87.0 | 90.2 | 87.6 |
| The Finals 11.11 | 20 | 91.6 | 88.0 | 89.9 | 87.2 |
| The Finals 11.11 | 50 | 92.6 | 88.9 | 90.3 | 87.6 |
| How to Fish | 10 | 95.1 | 92.1 | 95.8 | 93.5 |
| How to Fish | 20 | 92.4 | 89.2 | 93.1 | 90.7 |
| How to Fish | 50 | 91.8 | 88.3 | 90.9 | 88.4 |
| Desktop recording | 10 | 95.3 | 91.7 | 96.2 | 93.4 |
| Desktop recording | 20 | 96.0 | 92.3 | 96.0 | 93.2 |
| Desktop recording | 50 | 96.8 | 93.0 | 95.9 | 93.1 |
| Slay the Spire 2 | 10 | 96.0 | 92.6 | **100.1** | 97.5 |
| Slay the Spire 2 | 20 | 94.3 | 90.8 | 99.7 | 96.9 |
| Slay the Spire 2 | 50 | 94.8 | 91.2 | 99.6 | 96.7 |
| Aim trainer | 10 | 98.2 | 94.6 | 99.9 | 97.1 |
| Aim trainer | 20 | 97.4 | 93.8 | 99.0 | 96.2 |
| `game.mp4` | 10 | 98.2 | 94.7 | 99.1 | 96.3 |
| `game.mp4` | 20 | 97.4 | 93.6 | 98.5 | 95.7 |
| `game.mp4` | 50 | 97.9 | 94.0 | 98.3 | 95.4 |
| `calm.mp4` | 10 | 95.7 | 92.3 | 99.0 | 96.3 |
| `calm.mp4` | 20 | 96.3 | 93.0 | 98.4 | 95.6 |
| `calm.mp4` | 50 | 96.8 | 93.1 | 98.3 | 95.5 |

### An hour-long recording (P3-T3, Windows 11, 9 December 2026)

**Setup:**
- **The clip:** an hour of 1080p60, 3.52 GiB on disk (3.78 GB), with two sound tracks ("game" and "mic"). It was generated with the machine's own FFmpeg: `testsrc2` with temporal noise, `h264_nvenc` at 8 Mbps.
- **The copy:** a release test copy under `io.github.y4dd.sub20.test`.
- **The run:** `node scripts/perf/window.mjs --only long --clip hour-1080p60-2tracks.mp4 --mb 500`, twice, on a quiet machine.
- **The size:** 500 MB, because 20 MB refuses an hour.
- **The plan:** "1 h, 720p, H.264, 1 Mbps, Should look good".
- **What was measured:** private memory, summed per group of processes every 2 s.

| | Run 1 | Run 2 |
| --- | --- | --- |
| Opened to listed | 1.3 s; WebView2 500 MB, FFmpeg 311 MB (probe and filmstrip) | 1.3 s; WebView2 488 MB, FFmpeg 418 MB |
| Filmstrip in after that | 0.8 s; WebView2 peak 530 MB | 0.9 s; WebView2 peak 509 MB |
| Idle 20 s | WebView2 531 MB at peak, 486 MB at the end | 509, then 469 MB |
| Compress, whole | 162 s; FFmpeg peak 620 MB, WebView2 peak 530 MB | 159 s; FFmpeg 626 MB, WebView2 510 MB |
| 20 s after | WebView2 502 MB | 494 MB |
| Result | 481 MB for 500 (96%) | 481 MB |

Sub20's own process stayed at 7 to 8 MB throughout. Nothing grew: WebView2 ended where it began, give or take 30 MB.

**Time left against the real time,** run 1 (run 2 read the marks within 3 s of run 1 and said the same, apart from the 6% row). The real remainder is the compress's whole time less the time the reading was taken.

| At | Read after | Window said | Really left |
| --- | --- | --- | --- |
| 6% | 11 s | about 2 min (run 2: 3 min) | 151 s |
| 10% | 17 s | about 2 min | 145 s |
| 26% | 43 s | about 2 min | 119 s |
| 51% | 83 s | about 75 s | 79 s |
| 75% | 120 s | about 40 s | 42 s |
| 90% | 144 s | about 15 s | 18 s |

Within a third at every mark, and within a few seconds from halfway on.

**Not measured:**
- the owner's own recording;
- a real game's busier picture, which encodes slower but is read the same way;
- an MKV from OBS. Matroska's filmstrip and seeks differ, and that is P3-T2's.

### `h264_nvenc`'s floor on a busy 720p30 clip (P4-T2, Windows 11, 9 December 2026)

Measured for the write-up, so its floor figure has a source here. Same laptop: RTX 5070 Ti laptop GPU (driver 617.14), FFmpeg 9.0.2 (gyan.dev full build, from Scoop). One encode each, picture only (`-an`).

**The clip:** 60 s of 1280×720 at 30 fps, `testsrc2` with temporal noise, the same moving noise as `game.mp4`:
`ffmpeg -f lavfi -i "testsrc2=size=1280x720:rate=30:duration=60,noise=alls=12:allf=t+u" -c:v libx264 -preset ultrafast -crf 16 -pix_fmt yuv420p busy720.mp4` (559 MiB).

**The encodes** use the flags the engine builds for each encoder at the default effort (`command.rs`: `rate_flags`, `effort_flags`), written out by hand rather than taken from a job:
- `h264_nvenc`: `-c:v h264_nvenc -pix_fmt yuv420p -profile:v high -preset p4 -tune hq -b:v Nk -maxrate (1.2N)k -bufsize (2N)k -g 60`;
- `libx264`: the same with `-preset faster -tune film`.

The bitrate given is the file's size × 8 over 60 s.

| Asked for | `h264_nvenc` gave | `libx264` gave |
| --- | --- | --- |
| 300 kbps | 624 kbps | 292 kbps |
| 450 kbps | 627 kbps | 444 kbps |
| 600 kbps | 635 kbps | |
| 900 kbps | 931 kbps | |
| 1200 kbps | 1261 kbps | |
| Constant quantiser 51 (`-rc constqp -qp 51`), the coarsest | 712 kbps | |

- **The floor:** below about 620 kbps, asking less no longer makes the file smaller on `h264_nvenc`. Its coarsest constant quantiser still makes 712 kbps on this clip. `libx264` gives what it is asked.
- **Not measured here:** HEVC and AV1 on NVENC. "Engine against plain FFmpeg" above has `av1_nvenc` going to 397 kbps on Wukong at 720p.

### SVT-AV1 held to its bitrate (backlog, Windows 11, 9 December 2026)

Same machine and 26 clip-and-size cases as "First tries per encoder", through `perf --first-try --encoder libsvtav1`. FFmpeg 9.0.2 (gyan.dev, through Scoop) with SVT-AV1 v4.2.0, the version `scripts/ffmpeg-build/sources.json` pins. Default options: preset 8, single pass, plain average bitrate with no peak. The figures are sizes as a share of the target, one encode each.

**Why:** SVT-AV1 never missed, but it landed at 60 to 69% of the target on some cases: the two 2560×1600 recordings at 20 and 50 MB (planned at 2304×1440 and 2560×1600), the aim trainer, and `game.mp4` at 10 MB. A first aim over the plan can't fix that, since the same encoder lands at 98.8% elsewhere.

**What moves it:** SVT-AV1's own rate-control parameter `undershoot-pct`, passed as `-svtav1-params`. `game.mp4` at 10 MB, video only, at each setting:

| Setting | Share of the video bitrate |
| --- | --- |
| Default | 66.4% |
| 25 | 78.8% |
| 10 | 89.7% |
| 5 | 93.7% |
| 0 | 98.5% |

SVT-AV1's experimental `gop-constraint-rc=1` reached 98.5% too, but SVT-AV1 warns that it is a work in progress, so it was left out. `recode-loop=4` changed nothing (66.5%).

**The 26 cases** at the default, at 5 and at 10:

| Setting | Over | Smallest | Quartiles (lower, median, upper) | Largest |
| --- | --- | --- | --- | --- |
| Default | 0 of 26 | 59.8% | 74.5, 94.3, 97.2% | 98.8% |
| `undershoot-pct=5` | 0 of 26 | 59.6% | 92.2, 95.3, 97.2% | 98.8% |
| `undershoot-pct=10` | 0 of 26 | 59.6% | 89.8, 94.7, 97.2% | 98.9% |

- **Sub20 now passes `undershoot-pct=5`** on every SVT-AV1 try (`command::SVT_AV1_UNDERSHOOT`).
  - The cases that landed far under now land at 90.4 to 93.2%.
  - The cases that already landed near the target barely move: the largest is still 98.8%, Slay the Spire 2 at 10 MB.
  - 0 would bring `game.mp4` to 98.5% and leave no room on the cases that already sit at 98.8%.
- **The aim trainer stays under: it is the clip, not the encoder.** At 20 MB it is planned at 2,649 kbps, but at CRF 10, close to lossless, it needs only 1,221 kbps (video only). At 10 MB it moves from 69.0% to 76.4%.
- **Time:** single runs, so only a hint: the four 2304×1440 and 2560×1600 cases took 10 to 14% longer (Wukong at 20 MB 33.1 s to 36.6 s, How to Fish at 50 MB 30.2 s to 34.5 s), and `game.mp4` at 10 MB less (17.1 s to 14.9 s). Picture quality wasn't measured.
- **The Picture column is the AV1 plan,** not the H.264 one of the table this follows.
- **Confirmed after building it:** the engine's own command on `game.mp4` at 10 MB, with no override, came out at 92.5% (92.6% in the sweep).
- **Not measured:** other efforts (presets), and older SVT-AV1 builds, such as a distribution's FFmpeg. The strict loop still catches a miss there.

**How to rerun:** `node scripts/cargo.mjs run --release -p sub20-core --example perf -- --mb 20 --runs 1 --first-try --encoder libsvtav1 FILE`, for each clip and size.

| Clip | MB | Picture (AV1) | Default | 5 | 10 |
| --- | --- | --- | --- | --- | --- |
| The Finals 11.13 | 10 | 1728×1080 | 91.9 | 93.7 | 93.6 |
| The Finals 11.13 | 20 | 1728×1080 | 95.7 | 96.3 | 95.7 |
| The Finals 11.13 | 50 | 1728×1080 | 96.9 | 97.1 | 96.8 |
| Wukong | 10 | 1152×720 | 96.0 | 96.8 | 96.1 |
| Wukong | 20 | 2304×1440 | 69.0 | 93.2 | 89.4 |
| Wukong | 50 | 2560×1600 | 67.2 | 92.1 | 88.4 |
| The Finals 11.11 | 10 | 1728×1080 | 93.0 | 93.0 | 93.0 |
| The Finals 11.11 | 20 | 1728×1080 | 92.0 | 92.0 | 92.0 |
| The Finals 11.11 | 50 | 1728×1080 | 91.7 | 91.6 | 91.6 |
| How to Fish | 10 | 1152×720 | 92.2 | 94.9 | 92.3 |
| How to Fish | 20 | 2304×1440 | 68.9 | 92.1 | 88.7 |
| How to Fish | 50 | 2560×1600 | 65.7 | 90.4 | 87.1 |
| Desktop recording | 10 | 1728×1080 | 97.0 | 97.0 | 97.0 |
| Desktop recording | 20 | 1728×1080 | 96.0 | 96.1 | 96.1 |
| Desktop recording | 50 | 1728×1080 | 96.0 | 95.8 | 96.0 |
| Slay the Spire 2 | 10 | 1728×1080 | 98.8 | 98.8 | 98.9 |
| Slay the Spire 2 | 20 | 1728×1080 | 98.1 | 98.0 | 98.1 |
| Slay the Spire 2 | 50 | 1728×1080 | 90.9 | 92.8 | 91.0 |
| Aim trainer | 10 | 1706×1066 | 69.0 | 76.4 | 76.2 |
| Aim trainer | 20 | 1706×1066 | 59.8 | 59.6 | 59.6 |
| `game.mp4` | 10 | 1920×1080 | 68.1 | 92.6 | 88.8 |
| `game.mp4` | 20 | 1920×1080 | 97.2 | 97.2 | 97.2 |
| `game.mp4` | 50 | 1920×1080 | 97.7 | 97.7 | 97.7 |
| `calm.mp4` | 10 | 1920×1080 | 97.7 | 97.8 | 97.7 |
| `calm.mp4` | 20 | 1920×1080 | 97.2 | 97.3 | 97.3 |
| `calm.mp4` | 50 | 1920×1080 | 97.8 | 97.6 | 97.7 |

### A clip that already fits (P6-T3, Windows 11, 21 December 2026)

How much bitrate a result needs against its source's before more stops helping, for `plan::source_cap`. Same machine, FFmpeg 9.0.2.

**How:** 13 real clips that fit a Discord size, from 3.1 to 12.4 Mbps: eight H.264, three HEVC and two AV1, 720p to 2560×1600, 25 to 60 fps. The first 5 seconds of each (the packets copied, so nothing is lost), encoded with Sub20's default flags at k times that part's own bitrate and at about 41 Mbps (the "fill"), then `libvmaf` against the source on every fifth frame. No sound.

**The rule:** the smallest step measured where every clip's mean VMAF is within 2 points of its fill.

**The same codec, or a newer one.** The hardest clip each time is a 5.1 Mbps 1440p60 one:

| Encoder | k | Worst clip's mean (5th percentile) | Its fill |
| --- | --- | --- | --- |
| `h264_nvenc` | 1 | 92.9 (86.2) | 99.6 |
| `h264_nvenc` | 1.25 | 96.7 (88.4) | 99.6 |
| `h264_nvenc` | **1.5** | 98.1 (93.2) | 99.6 |
| `hevc_nvenc` | **1.5** | 98.3 (94.3) | 99.6 |
| `av1_nvenc` | **1.5** | 97.7 (93.6) | 99.6 |
| `libx264` | 1.5 | 93.4 (88.8) | 99.6 |
| `libx264` | 2 | 96.5 (92.4) | 99.6 |
| `libx264` | **2.5** | 97.9 (94.1) | 99.6 |
| `libx265` | **2.5** | 98.1 (93.3) | 99.4 |
| `libsvtav1` | **2.5** | 97.3 (92.3) | 99.1 |

- The NVENC rows ran every H.264 clip, and HEVC and AV1 on NVENC all 13. The CPU encoders at 2 and 2.5 ran the two hardest H.264 clips only.
- **So the headroom is 1.5 on NVENC and 2.5 on the CPU encoders.** Unmeasured hardware encoders get 2.5.

**To H.264 from a newer codec,** the worst clip of three HEVC (a 4.8 Mbps 1080p60 one) and of two AV1:

| Source | Encoder | k 1.5 | 2.25 | 3 | Fill |
| --- | --- | --- | --- | --- | --- |
| HEVC | `h264_nvenc` | 97.1 | 99.1 | 99.5 | 99.8 |
| HEVC | `libx264` | 93.5 | 97.7 | 99.0 | 99.8 |
| AV1 | `h264_nvenc` | 98.0 | 98.1 | 98.2 | 98.2 |
| AV1 | `libx264` | 97.9 | 98.2 | 98.4 | 98.5 |

- The planner's own codec weights (HEVC 1.5, AV1 1.8) times the headroom cover both: 2.25 and 2.7 on `h264_nvenc`, 3.75 and 4.5 on `libx264`. The two AV1 clips needed less, but two are too few to go lower.

**A trimmed clip.** A source's bitrate is its average, and the kept part may be the busy one. The busiest stretch against the file's average, from the packet sizes of the owner's clips at least one and a half times as long:

| Stretch | Clips | Median | 90th percentile | Most |
| --- | --- | --- | --- | --- |
| 3 s | 104 | 1.24 | 1.50 | 2.11 |
| 5 s | 82 | 1.16 | 1.33 | 2.02 |
| 10 s | 50 | 1.10 | 1.24 | 1.75 |

- **So a trimmed clip gets 1.5 more.** On the worst clip that still leaves the busiest 3 seconds 1.07 times their own bitrate on NVENC.

**A floor for nearly still clips.** The clips above run at 3.1 Mbps and more. A slideshow or a screen recording averages far less, with its bits in a few keyframes, and Sub20 writes a keyframe every 2 seconds. The review found that 1.5 or 2.5 times such an average blurs it: a 91 kbps slideshow at 137 kbps on `h264_nvenc` had a worst frame of 61.7, and at 228 kbps on `libx264` 37.9. So the cap never goes under a bitrate set by the picture. Three generated 1080p clips made from the site's screenshots (slides at 30 and 60 fps, 100 kbps; a slow scroll at 60 fps, 265 kbps), whole, every third frame, at the planner's density (kbps per megapixel, weighted for codec and frame rate):

| Density | Lowest mean | Lowest frame | 1080p30 H.264 |
| --- | --- | --- | --- |
| 550 (good) | 96.0 | 81.6 | 1140 kbps |
| 1000 | 96.9 | 89.7 | 2074 kbps |
| **1400 (sharp)** | 97.0 | 93.6 | 2903 kbps |
| 2000 | 97.1 | 94.6 | 4147 kbps |
| The 20 MB plan | 97.3 | 96.8 | 13.5 Mbps |

- Over `libx264`, `h264_nvenc`, `hevc_nvenc` and `av1_nvenc`.
- **The floor is the planner's "sharp",** so a capped result keeps a sharp verdict. At it every mean is within 0.3 points of the plan's. The files stay small, 0.5 to 2.2 MB, because an easy picture doesn't use what it is given.
- None of the clips in the tables above has a cap under it.

**Whole jobs through the engine** at 20 MB, on `h264_nvenc` unless named:

| Source | Planned | Tried at | Result |
| --- | --- | --- | --- |
| H.264, 4.9 MB, 9 s | 18.8 Mbps | 6.8 Mbps | 6.8 MB |
| The same, `libx264` | 18.8 Mbps | 11.4 Mbps | 11.2 MB |
| HEVC, 4.8 MB, 13 s | 12.5 Mbps | 6.6 Mbps | 5.8 MB |
| HEVC, 1.4 MB, 4 s | 36.8 Mbps | 5.6 Mbps | 1.35 MB |
| HEVC, 10.9 MB, 21 s | 7.5 Mbps | 7.5 Mbps | 19.8 MB |

- **The last one still grows, and should:** 20 MB is 1.8 times its bitrate, under the 2.25 H.264 needs to match HEVC.
- **Not measured:** busy real clips under 3.1 Mbps (a generated 1 Mbps 1080p60 fractal zoom scored 86 at the floor against 93 near the plan), other efforts, a picture scaled down (it needs less; the cap ignores that), and by eye.

## Releases and CI

- **CI** runs fmt, clippy with warnings as errors, the tests with FFmpeg
  installed, svelte-check, both builds, `npm audit` and `cargo deny`, on
  Windows, macOS and Ubuntu.
- **The release workflow passed a dry run** on 13 November 2026: every
  download, a signed update entry for each, and the checksums. It uses
  plain `tauri build` and Sub20's own scripts, because `tauri-action` can't
  give two kinds of download their own update entries.
- **Timings:** from an empty cache, about 12 to 13 minutes. With the cache
  saved from `main`, about 5 to 6 minutes: compiling falls to 20–80 seconds
  per system, and packaging is most of what's left.
- **Sub20's own FFmpeg** (9.0.2, revision 1) is published with every source
  archive and the build scripts as the pre-release `ffmpeg-9.0.2-1`. The
  archives are 36 MB (Windows), 25 MB (Linux) and 19 MB (macOS).

Download sizes on a dry run:

| File | Sub20 | Without FFmpeg |
| --- | --- | --- |
| Windows installer | 31 MB | 2.8 MB |
| macOS disk image | 32 MB | 3.7 MB |
| Linux deb | 39 MB | 4.9 MB |
| Linux rpm | 39 MB | 4.9 MB |
| Linux AppImage | 110 MB | 79 MB |

The AppImage is large because it carries its own WebKitGTK and GTK; the
deb and rpm use the system's. With general FFmpeg builds the Windows
installer had been about 97 MB.

## Stated lengths

How far the picture ends before the length a file states, on 80 of the
owner's recordings (21 December 2026, FFprobe 9.0, stream against
container duration): never more than 0.043 s. A result counts as cut short
from 0.5 s missing, or 1% of a longer clip, 5 s at most
(`engine::clearly_short`). FFmpeg's own `out_time` can't be the only
measure: on a clip of 1 frame a second it ended at 17 s (`h264_nvenc`) and
18 s (libx264) of 20 s written in full.

**Reading a result's packets every time** (P8-T2, 22 December 2026, FFprobe
9.0.2): about 0.09 s on a small file, 0.31 to 0.39 s on 450 MB. Its stated
lengths are no use for this: an empty picture track in an MKV or fragmented
MP4 is given the file's length, and a libx264 MP4 whose picture ends at 11.9 s
stated 5.03 s (two last frames after a still).

**A source's stated lengths don't settle it alone.** A healthy clip whose
last frame is held for 7 s states 11.97 s of picture; libx264 and SVT-AV1
gave 5.0 s, NVENC 11.97 s. FLV states no track's length. So the source's
packets are listed around that point too (`engine::gave_out`). Two scripts of
the rule, of 105 and 113 made cases, healthy, dead and cut off, in MP4,
fragmented MP4, MOV, MKV, WebM, FLV, AVI, TS, WMV and MPEG, were right on all
of them with 9.0.2; the e2e tests hold the main ones. On Ubuntu's 6.1.1 the
second was right on 75, and the other 38 are trims inside a held frame, which
9.0.2 leaves without a picture and 6.1.1 fills by repeating a frame.
FFmpeg's "partial file" warning can't stand in for it: it was
missing for 10 of 12 cut-off 30 Mbps clips. FFprobe's `-read_intervals` needs
an end: with none it listed nothing in 24 of 255 reads, with exit code 0; with
one, in 0 of 765.

## Trimming MPEG streams

What it costs to find a keyframe before a trim and decode from there
(P8-T5, 23 December 2026: FFmpeg 9.0.2, RTX 5070 Ti laptop, an hour of
1080p60 H.264 `.ts` at about 10 Mbps, 4.67 GB, generated; 20 s from
3330.5 s with `h264_nvenc` and `-hwaccel auto`; medians of 3):

| | Keyframe every 2 s | Every 250 frames (4.2 s) |
| --- | --- | --- |
| Decoded before the trim | 3.7 s | 8.9 s |
| Finding the keyframe | 79 ms | 82 ms |
| The encode, before and now | 2539 and 2918 ms | 2329 and 3316 ms |
| A still, before and now | 250 and 463 ms | 721 and 562 ms |
| A strip of 12, before and now | 889 and 1981 ms | 1701 and 4606 ms |

"Now" for a still and the strip includes finding the keyframe. Before, the
still was the next keyframe's picture. The arguments timed had `-start_at_zero`
and no clock in the offset, which the final ones changed; what is decoded is the
same. With no keyframe near, looking 40,
160, 640 and 2,560 s back took 0.2, 0.5, 1.1 and 4.1 s, once per job; with
none at all, decoding 600 s from the beginning and encoding 20 s took 44.9 s.

**Five versions of FFmpeg** on made clips (9.0.2 here; 4.4.2, 6.1.1, 7.1.6
and 9.1 in containers on CI). Told what the file's clock says, each gave the
right picture and sound: between keyframes and after the last, muted, mixed
or with one track alone, with sound that begins 2 s before the picture, and
across a still of 40 s. 10 s across a jump of 980 s in the clock came out as
the first 5 s. The clip with a hole in one of its tracks couldn't be made on
4.4.2. With a plain second `-ss` instead, 6.1.1 showed 11.03 s (`.ts`) and
11.97 s (`.mpg`) for a muted trim from 12.5 s, and all five began 2 s late
on the early sound left out, when they decoded from the beginning.

## Sub20 Lite

Built in November 2026: the shared planner as WebAssembly (about 170 kB),
the backend on WebCodecs and Mediabunny, the capability flags, the
manifest, service worker and Android share target, the browser check, the
phone layout (checked at 375×812, both schemes). The page is about 155 kB
before the first video.

**First size test** (12 November 2026: Windows 11, RTX 5070 Ti, Chromium
156, 20 MB, six generated clips with moving noise: 720p30, 1080p60, a
2-minute 1080p60, 1440p60 HEVC, 4K30, and a 1080×1920 HEVC clip):

| Bitrate mode | Under on the first try | First try lands at |
| --- | --- | --- |
| Constant | 6 of 6 | 97.7–99.3% of the limit |
| Variable | 2 of 6; the rest needed one retry | up to 105% |

GPU encodes ran at 2 to 15 times real time. A 105 MB 1080p60 clip came out
at 19.4 MB in about 11 s.

Two traps found and fixed in `fit.ts`:

- **The frame rate has to be passed** to the encoder; without it, 60 fps
  clips came out at about twice the target.
- **The GPU can refuse a size the browser says it supports.** This GPU's
  H.264 encoder takes 1440p30 but not 1440p60; the browser then quietly
  used its software encoder, which wouldn't go below about 4.7 Mbps (three
  attempts at 26.5 MB). Lite now asks with the real frame rate and steps
  down to a size the GPU takes.

## The website

The home page was built on 13 November 2026 (plan 1 has the details). The
screenshots under `site/public/img` were taken from the app on the mock
backend.

### Short trims on `h264_nvenc` (0.9.8's check on the graphics card, Windows 11, 23 December 2026)

`main` at `bcca5ee`, through the `compress` example's `--trim`. RTX 5070 Ti laptop GPU, FFmpeg 9.0.2.

**This week's fixes on the three NVENC encoders:** nine generated clips of 12 s (MP4, MKV and TS; a picture shorter than its sound; a second sound track that starts late; a TS and an MP4 cut in half; an MP4 whose picture dies at 5 s, and one whose sound does), whole and trimmed from 4 to 10 s, at 5 MB.
- All 54 results are under the limit.
- The halved MP4 and the two with a dead track are said to end early each time (18 of 18), with the right track and time; nothing else is. The halved TS states no length, so nothing can tell.
- The trimmed TS begins 0.18 s late, the fault P8-T5 fixes.

**The owner's recordings, read only:** 14 of them, each at 5 MB (1 to 9 s), 10 MB (2 to 17 s) and 20 MB (4 to 24 s), `h264_nvenc`.

| Size | First try over | By |
| --- | --- | --- |
| 5 MB | 6 of 14 | 2.5 to 9.2% |
| 10 MB | 7 of 14 | 0.8 to 7.4% |
| 20 MB | 6 of 14 | 0.0 to 12.8% |

- One retry was enough each time, landing at 93.0 to 99.9%. None changed the picture's size or the encoder.
- "First tries per encoder" had 5 of 26 over, on whole clips.
