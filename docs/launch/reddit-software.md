# r/software

<!--
Numbers and where they come from:
- 20 MB free limit, and 20,971,000 bytes uploaded / 20,972,000 refused: docs/plans/record.md "Settled first".
- Nine of the owner's NVIDIA app clips over 20 MB all came out under 20 MB, at 88 to 99.7% of the limit (November 2026): record.md "Real clips".
- A 30 s, 218 MB clip to 19.79 MB in 3.30 s: record.md "Performance (P1-T2)" (8 December 2026).
- Everything else is what the README says the app does.
-->

**Status:** draft, not posted. **When:** Tuesday 26 January 2027, or a game community that day: whichever's rules allow it.

## Rules

**Not read for this draft.** Reddit refused automated access, so nobody here could read r/software's rules. Read them the week you post, quote the part on self-promotion here, and note the date.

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

No account, nothing is uploaded, no ads. Windows and Linux; no macOS version. Sub20's automated tests pass on Linux, but nobody has tried the installed app on a Linux desktop yet.

Download: https://github.com/Y4dd/Sub20/releases/latest
Site: https://y4dd.github.io/Sub20/
```
