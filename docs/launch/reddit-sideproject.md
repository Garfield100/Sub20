# r/SideProject

<!--
Numbers and where they come from:
- 20 MB free limit: docs/plans/record.md "Settled first".
- A 30 s, 218 MB clip to 19.79 MB in 3.30 s on an RTX 5070 Ti: record.md "Performance (P1-T2)" (8 December 2026).
- No other figures.
-->

**Status:** draft, not posted. **When:** Tuesday 23 February 2027.

## Rules

Second-hand, on 2026-12-25 (Reddit refused automated access): [willitstay.com](https://willitstay.com/r/SideProject), which last checked on 2026-12-23, says the subreddit publishes no formal rules and is for sharing side projects and getting feedback. Reddit's spam filters still apply. Look at the page yourself that week and replace the line below.

> `[[RULES: what the subreddit says about self-promotion, quoted, from https://www.reddit.com/r/SideProject/about/rules, read on DATE]]`

If the rules don't allow this post, don't post it. The readers are mostly other makers, so ask for feedback and answer it.

## Title

```
I made a free app that trims a clip and gets it under Discord's upload limit
```

## Body

```
I kept cutting game clips and re-encoding them by hand to get under Discord's 20 MB, so I made an app that does both. You drop a video in, drag two handles to keep the good part, pick a size and press Compress. If the result lands over the size, it encodes again by itself.

On my NVIDIA card (an RTX 5070 Ti) a 30-second, 218 MB clip became 19.79 MB in about 3 seconds. Only NVIDIA's encoder has been tried; if an encoder fails, the CPU takes over. Sub20's automated tests pass on Linux, but nobody has tried the installed app on a Linux desktop yet.

It's free and open source, for Windows and Linux, with no account and nothing uploaded.

What I'd like to know: is anything on the first screen unclear?

https://github.com/Y4dd/Sub20
```
