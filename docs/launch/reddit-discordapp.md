# r/discordapp

<!--
Numbers and where they come from:
- Free limit 20 MB (20 MiB): a free account uploaded 20,971,000 bytes and was refused 20,972,000, 12 November 2026: docs/plans/record.md "Settled first".
- The size picker's four limits, 20 MB Free, 50 MB Nitro Basic, 100 MB Server boost, 1 GB Nitro: the owner's check against Discord's own pages, P2-T5 and P2-T12 (9 December 2026); PLAN.md decisions log.
- Nine of the owner's NVIDIA app clips over 20 MB came out under, at 88 to 99.7% of the limit: record.md "Real clips" (November 2026).
- On a Windows computer H.264, HEVC and AV1 all played inline in Discord; on a phone H.264 and HEVC did and AV1 did not (owner's test, 15 November 2026): CLAUDE.md "Planned next", "Discord facts".
-->

**Status:** draft, not posted. **When:** Tuesday 16 February 2027, or a game community that day. This is the audience with the problem, and likely the strictest rules about self-promotion: if the rules forbid it, skip the post. Don't answer other people's threads with the link unless the rules allow it, and say it's yours when you do.

## Rules

**Not read for this draft.** Reddit refused automated access, so nobody here could read r/discordapp's rules. Read them the week you post, quote the part on self-promotion here, and note the date.

> `[[RULES: the sentence(s) on self-promotion, quoted, from https://www.reddit.com/r/discordapp/about/rules, read on DATE]]`

If the rules don't allow this post, don't post it.

## Title

```
I made a free app that trims a clip and fits it under Discord's upload limit
```

## Body

```
When Discord says a clip is too large, you have to cut it and re-encode it smaller. I kept doing both by hand, so I made one app that does both. It's free and open source, for Windows and Linux. Sub20's automated tests pass on Linux, but nobody has tried the installed app on a Linux desktop yet.

You drop the video in, drag two handles to keep the part you want, pick the limit, and press Compress. The size picker is named after Discord's limits: 20 MB (free), 50 MB (Nitro Basic), 100 MB (a server boost) and 1 GB (Nitro). When it's done, Ctrl+C copies the file, so Ctrl+V in Discord attaches it, or you can drag it out of the window into a channel.

The 20 MB is a real number: I checked it by uploading, and a file of 20,971,000 bytes went through on a free account and 20,972,000 didn't. Sub20 measures every result and never saves one over the size you picked. Nine of my own NVIDIA app clips over 20 MB all came out under it.

Sub20 also offers HEVC and AV1, but they don't play everywhere. In a test I ran, on a Windows computer H.264, HEVC and AV1 all played inline in Discord, and on a phone H.264 and HEVC did but AV1 didn't. H.264 is the default for that reason.

It's not affiliated with Discord. Nothing is uploaded and there's no account.

https://github.com/Y4dd/Sub20/releases/latest
```
