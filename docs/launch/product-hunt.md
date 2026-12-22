# Product Hunt

<!--
Numbers and where they come from:
- The sizes, the strict limit and "nothing is uploaded": README and CLAUDE.md "Hard rules".
- 20,971,000 bytes uploaded / 20,972,000 refused, 12 November 2026: docs/plans/record.md "Settled first".
- A 30 s, 218 MB clip to 19.79 MB in 3.30 s, RTX 5070 Ti, 8 December 2026: record.md "Performance (P1-T2)".
-->

**Status:** draft, not posted. **When:** parked (owner, 2026-12-21); not on the calendar.

## Rules

**Not read for this draft.** Product Hunt refused automated access, so its launch guidelines weren't read, and neither were the field limits (tagline length and so on). Read them when you schedule the launch, note the date, and cut the text below to fit.

> `[[RULES: what Product Hunt's guidelines say about launching, about makers asking for upvotes, and the field limits, quoted, with the date read and the link]]`

Don't ask anyone to upvote. Say you're the maker.

## Fields

- **Name:** Sub20
- **Tagline:** Trim a clip and fit it under Discord's upload limit
- **Link:** https://y4dd.github.io/Sub20/
- **Topics:** `[[OWNER]]` (pick from what Product Hunt offers: something near video, developer tools or open source)
- **Gallery:** `[[DEMO]]`, then the window's screenshots from the site
- **Description:**

```
Sub20 trims a video and compresses it under a size you choose, made for Discord's upload limits. Drop a video in, drag two handles, pick a size, press Compress. Every result is measured and never saved over the size. Free, open source, no account, nothing uploaded. Windows and Linux.
```

## The maker's first comment

```
Hi, I'm the maker. I was always cutting clips and then re-encoding them by hand to get under Discord's 20 MB, so I made one app that does both.

You drop videos in, trim each with two handles, pick a size (20 MB is the default; I checked it by upload: 20,971,000 bytes went through and 20,972,000 didn't), and every result comes out under it. If a result lands over, it's encoded again at a lower bitrate, and a file over the size is never saved. On my RTX 5070 Ti a 30-second, 218 MB game clip became 19.79 MB in about 3 seconds.

It's free, MIT licensed, has no account and uploads nothing. It's for Windows and Linux; there's no macOS version. Sub20's automated tests pass on Linux, but nobody has tried the installed app on a Linux desktop yet.

What I haven't verified: only NVIDIA's encoder has been tried. If an encoder fails, the CPU takes over, and I'd like to hear how Intel and AMD cards go.

What would you want it to do that it doesn't?
```
