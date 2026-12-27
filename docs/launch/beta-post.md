# The beta message

For finding testers before 1.0. **It can go out now:** 0.9.8 is published, and 0.9.6 kept a clip's location in the compressed file. The wait for testers ends on 10 January 2027 with whatever has come in.

It asks for five minutes, not a week. Change anything that doesn't sound like you.

## 1. The two people who already used it

> hey, new version of Sub20 is out. could you run one clip through it and tell me if it looks right, and what graphics card you have?
> https://github.com/Y4dd/Sub20/releases/latest

## 2. Friends who share clips

One at a time, not a post in a server. Pick the ones who often send clips, whichever graphics card they have.

> you send clips on discord a lot, right? I made a thing that trims them and gets them under the 20 MB limit. want to try it on your next one and tell me what annoys you? you can try it in the browser first, nothing to install: https://y4dd.github.io/Sub20/app/

If they like it, send the app: `https://github.com/Y4dd/Sub20/releases/latest` (Windows complains that it isn't signed: More info, then Run anyway).

Two questions are worth more than any post:
- **To the friend who still uses it:** "what made you keep it, and what did you do before?"
- **To anyone who tried it once:** "what did you use for your last clip instead?"

**Not in servers where you're new.** A stranger's link to an unsigned installer looks like malware, and moderators treat it that way. In a server that knows you, ask a moderator first, and link the browser version, never a download.

## 3. A "help wanted" issue on GitHub

Strangers have already picked up issues here and had their changes merged, so this has the best record so far. Opened 2026-12-22: [Y4dd/Sub20#8](https://github.com/Y4dd/Sub20/issues/8).

**Title:** Does Sub20 encode on your Intel or AMD graphics card?

> **Where:** Sub20 0.9.8 or later, on a computer with an Intel or AMD graphics card.
>
> **What happens:** nobody has seen these encoders finish a job in Sub20. Only NVIDIA has been tried. If one fails, the CPU takes over, so nothing is lost, but it's slower.
>
> **What to do:** compress one clip with H.264. Check that it looks right. In Settings, press "Copy diagnostics" at the very bottom.
>
> **Done when:** you've posted the diagnostics (your home folder is hidden in them, but the video's file name and folder aren't), whether it said "Compressing on the Intel GPU", "AMD GPU" or "CPU" while it ran, and whether the picture was right. A failure is just as useful as a success.

## When someone answers

- Thank them, then ask in a DM: "Could you open Settings, press Copy diagnostics at the very bottom and paste it here? It shows the video's file name and folder, so check you're fine with that." It says which encoder ran, which they can't always tell.
- Paste what they sent to the Main Agent. A bug becomes a GitHub issue.
- Ask: "Can I quote you, and how big was the clip before and after?" Nothing goes on the site without a yes.
- No answer after three days is normal. Don't chase.

## A subreddit

Not before 1.0. Reddit's rules couldn't be read for this file, and the weekly posts from 27 January cover it (`README.md`).
