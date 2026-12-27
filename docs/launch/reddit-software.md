# r/software

<!--
Numbers and where they come from:
- 20 MB free limit, and 20,971,000 bytes uploaded / 20,972,000 refused: docs/plans/record.md "Settled first".
- Nine of the owner's NVIDIA app clips over 20 MB all came out under 20 MB, at 88 to 99.7% of the limit (November 2026): record.md "Real clips".
- A 30 s, 218 MB clip to 19.79 MB in 3.30 s: record.md "Performance (P1-T2)" (8 December 2026).
- 2.8 Mbit/s for 20 MB over 60 s: arithmetic, 20 × 1024 × 1024 × 8 / 60.
- Everything else is what the README says the app does.
-->

**Status:** draft, not posted. **When:** Wednesday 27 January 2027, or a game community that week: whichever's rules allow it.

## Rules

Second-hand, on 2026-12-25 (Reddit refused automated access). [willitstay.com](https://willitstay.com/r/software) (checked 2026-12-22) and [rankhog.com](https://rankhog.com/subreddits/software) (2026-12-20) both quote it as "Don't promote your own software unless its open source. Permanent ban." In short:

- Sub20 is open source, so a post looks allowed. An exception is also described: Wednesdays, with the right flair, and with something useful beyond the software. It isn't clear whether that applies to open source too, so **do all three**. The tip at the end of the body is the useful part.
- A hidden karma minimum applies. If the post is removed, message the moderators for a review; don't post it again.
- [replyhey.com](https://www.replyhey.com/subreddits/software) (2026-11-03) only says promotion is restricted.

Because the penalty is a permanent ban, read the rules yourself that day and quote them here. If anything is unclear, ask the moderators first.

> `[[RULES: the sentence(s) on self-promotion, quoted, from https://www.reddit.com/r/software/about/rules, read on DATE]]`

If the rules don't allow this post, don't post it.

## Title

```
Free app to trim a video and shrink it under Discord's 20 MB limit (Windows, Linux)
```

## Body

```
If you send clips on Discord you know the message: file too large. Sub20 is a free, open-source desktop app for that one job. Drop the video in, drag two handles to keep just the part you want, pick a size (20 MB by default, the free limit), press Compress. The result comes out under the size, and you paste it into Discord with Ctrl+V or drag it out of the window.

What it does: it works out the bitrate from the size and the length of what you kept, measures the result, and encodes again by itself if it landed over. A file over the size is never saved. On my NVIDIA card (an RTX 5070 Ti) a 30-second, 218 MB game clip became 19.79 MB in about 3 seconds. Only NVIDIA's encoder has been tried; if an encoder fails, the CPU takes over. Nine of my own NVIDIA app clips over 20 MB all came out under, at 88 to 99.7% of the limit.

If you'd rather do it by hand in another tool, the sum is simple: the size in megabits divided by the length in seconds is the most bitrate you can use, picture and sound together. 20 MB over a minute is about 2.8 Mbit/s, so aim a little under that.

No account, nothing is uploaded, no ads. Windows and Linux; no macOS version. Sub20's automated tests pass on Linux, but nobody has tried the installed app on a Linux desktop yet.

Download: https://github.com/Y4dd/Sub20/releases/latest
Site: https://y4dd.github.io/Sub20/
```
