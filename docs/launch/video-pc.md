# Short video: "Discord says file too large? Fix it in 5 seconds" (PC)

<!--
Numbers and where they come from:
- None are written into the script. The numbers on screen are the ones in the animation (P4-T5): the before size, the after size and the seconds.
- For reference only: the engine measured a 30 s, 218 MB game clip becoming 19.79 MB in 3.30 s for the whole job, first try (RTX 5070 Ti, 8 December 2026: docs/plans/record.md "Performance (P1-T2)"). The animation's own clip will differ.
-->

**Status:** draft script, not made. **When:** parked (owner, 2026-12-21); not on the calendar. **For:** a PC. The iPhone and Android videos are dropped (owner, 2026-12-09).

## What it is made from

The demo is an animation drawn from the window itself, not a screen recording (owner, 2026-12-09, P4-T5): the mock driven through the story, so no real Discord server shows, and its last beat, the clip arriving in a chat, is drawn in the site's own palette and fonts, never Discord's look. This video reuses that animation, with your voice or text on top. If you decide you want a real Discord moment, P4-T5 says to ask first about a throwaway server.

## One check before the title stays

The title promises five seconds. Time the story from the drop to the result in the animation. If it's over five seconds, change the title to what the clock says, `[[TITLE: the real time, from the animation]]`, not to a rounder number. Compressing alone took 3.30 s on the engine's own test clip, but the drop and the handles are part of the story.

## Shots, in order

About 20 seconds, taken from the animation's beats:

1. **The problem, 2 seconds.** The clip, with its size over the limit: "Too large for Discord". On-screen text: "File too large".
2. **Drop it in, 2 seconds.** The clip in Sub20, with the bracket's two handles on the filmstrip.
3. **Trim, 3 seconds.** The left handle, then the right. On-screen text: "Keep the good part".
4. **Size, 2 seconds.** The size picker shows 20 MB (Free). The plan row says what it will look like. On-screen text: "Pick the size".
5. **Compress, 3 seconds.** The bar fills across the trimmed range, then the result shows its size: `[[BEFORE MB]] to [[AFTER MB]]`, as in the animation.
6. **Into the chat, 3 seconds.** Copy, then the clip arrives in the drawn chat. On-screen text: "Done".
7. **End card, 2 seconds.** "Sub20. Free and open source. https://y4dd.github.io/Sub20/". Nothing else: no claims, no stars.

## Voice-over, if there is one

Short, in your own words. A version to start from:

> "Discord says your clip is too large. Drop it in Sub20, trim it with two handles, pick 20 megabytes, and press Compress. Copy, paste, done. It's free and open source, and your video never leaves your computer."

Every sentence there is something the app does: the video is never uploaded; the sizes are Discord's. Keep it that way if you change it.

## Caption and description

```
Discord says "file too large"? Trim the clip and fit it under the limit with Sub20: free, open source, Windows and Linux. https://y4dd.github.io/Sub20/

Sub20's automated tests pass on Linux, but nobody has tried the installed app on a Linux desktop yet.
```

## Not in this script

- A comparison with other tools. The video is the job, done once.
- Any GPU claim beyond what is on screen. Don't say "on the GPU" unless the FFmpeg log, one click away in the window, shows a GPU encoder ran.
