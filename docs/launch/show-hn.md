# Show HN: facts to write from

**There is no draft here, on purpose. You write the title, the first comment and every reply yourself.** Hacker News bans generated and AI-edited text, and this folder is written by an agent. So this file holds only facts and figures: don't paste from it, and don't ask an agent to polish what you wrote.

- "Please don't put generated text in HN posts." and "Write your text yourself" ([guidelines](https://news.ycombinator.com/newsguidelines.html), In Submissions, read 2026-12-21)
- "Don't post generated text or AI-edited text. HN is for conversation between humans." (the same page, In Comments)

**Status:** not posted. **When:** Tuesday 9 February 2027, only with a free hour that day and an account Hacker News lets post one. Otherwise skip it.

## Before that day

- **Check your account.** Hacker News is ["temporarily restricting Show HNs"](https://news.ycombinator.com/showlim), mostly because of people new to the site (read 2026-12-21). If yours is new, skip this post rather than work around the limit.
- **Read the [Show HN page](https://news.ycombinator.com/showhn.html) again.** On 2026-12-21 it asked for:
  - a title that begins with "Show HN";
  - something people can try, without a signup or an email. A blog post doesn't count, so link the repository: `https://github.com/Y4dd/Sub20`. The write-up can go in your comment;
  - something you worked on personally and are around to discuss;
  - no asking friends to upvote or comment.
- **Search Hacker News** for an earlier Sub20 post. It takes the app as a whole, not a new version of it.
- **Hacker News doesn't show Markdown.** Write plain text.

## What Sub20 is

- Trims a video with two handles, then compresses it under a size you pick. Made for Discord's upload limits.
- A Rust engine that runs FFmpeg, in a Tauri window. MIT. Windows and Linux; no macOS app.
- No account, no upload. The update check is the only request the app makes by itself, and Settings can turn it off.
- Why you made it: `[[OWNER]]`

## The figures

All from your machine: Windows 11, RTX 5070 Ti laptop GPU, FFmpeg 9.0.2. "Record" is [`docs/plans/record.md`](../plans/record.md).

| Fact | Figure | Where it comes from |
| --- | --- | --- |
| Discord's free limit, tried by upload on 12 November 2026 | 20,971,000 bytes went through, 20,972,000 didn't (20 MiB is 20,971,520) | Record, "Settled first" |
| Over the limit | Never saved. Measured after each encode, then encoded again lower, up to 2 more times per encoder and picture size | crates/core/CLAUDE.md |
| First tries over the target, of 26 clip-and-size cases | `h264_nvenc` 5, `hevc_nvenc` 20, `av1_nvenc` 19 | Record, "First tries per encoder" (8 December 2026) |
| The same, after aiming 7% under on the first try | `hevc_nvenc` 3, `av1_nvenc` 4 (`h264_nvenc` has no aim from 30 s on) | Record, "A first aim per encoder" (9 December 2026) |
| `h264_nvenc` under 30 s, first tries over, of 304 | 193; 66 after aiming 0.6 s of video under, 20% at most | Record, "First tries on short clips" (23 December 2026) |
| `h264_nvenc`'s floor on a busy 720p30 clip, generated | About 620 kbps: asked for 300, it gave 624. Its coarsest constant quantiser, 51, gave 712. libx264, asked for 300, gave 292 | Record, "`h264_nvenc`'s floor" (9 December 2026) |
| When a GPU encoder is at its floor | A retry that shrinks the file by less than 5%. Then one picture size smaller on the same encoder (720p at the least), and only then the CPU | crates/core/CLAUDE.md |
| What that step saved on one generated clip at 20 MB | 24.7 s ending on libx264 at 1080p, against 18.2 s on `h264_nvenc` at 720p | Record, "A first aim per encoder" |
| SVT-AV1 landed low on some clips | 60 to 69% of the target at its defaults; 90 to 93% on those with `undershoot-pct=5`, bar one easy clip; none of 26 over | Record, "SVT-AV1 held to its bitrate" (9 December 2026) |
| A size too small for the length | Refused before it starts: 20 MB holds 37 minutes at most of a 2-hour video | Record, "Real clips" |
| A real 30 s game clip, 218 MB | 19.79 MB in 3.30 s for the whole job, first try, one run | Record, "Performance (P1-T2)" (8 December 2026) |
| A generated hour of 1080p60 with two sound tracks, at 500 MB | 481 MB in about 160 s, two runs | Record, "An hour-long recording" (9 December 2026) |
| Memory with an empty list | Sub20's own process 7 MB; WebView2, which draws the window, 214 MB | Record, "Performance (P1-T2)" |

The write-up has the method in full: `https://y4dd.github.io/Sub20/exact-file-size/` (live).

## What hasn't been tried, worth saying first

- Of the GPU encoders, only NVIDIA's has finished a job. Intel, AMD and Linux GPU encoders have only been seen to fail over to the CPU.
- Linux: Sub20's automated tests pass there, but nobody has tried the installed app on a Linux desktop yet.
- Ask for what you'd like to hear: results from Intel and AMD cards.

## If asked

Facts, not answers. Say "I don't know" where it is true.

- **HandBrake:** more control, and better for films. The site's compare page says it has no setting for a file size; check its current version before you repeat that.
- **LosslessCut:** cuts without encoding, so instant and lossless, but a cut can still be over 20 MB. Sub20 can also cut its own finished result shorter without encoding again.
- **Windows's warning:** 1.0 isn't code-signed. More info, then Run anyway. Each release lists SHA-256 checksums, and updates are signed with a key of the app's own.
- **FFmpeg's licence:** Sub20 is MIT; FFmpeg is a separate GPL 3 program beside it, built by the project, with its sources and build scripts published. There is a smaller download without it.
- **AI:** the repository shows that agents did much of the building. Say so plainly.
- **Tauri over Electron:** `[[OWNER]]`
