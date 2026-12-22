# The beta message

For finding testers before 1.0. **Send it once 0.9.7 is published**, not before: 0.9.6 keeps a clip's location in the compressed file. The wait for testers ends on 10 January 2027 with whatever has come in.

It asks for five minutes, not a week. Change anything that doesn't sound like you.

## 1. The two people who already used it

> Hey, I put out a new version of Sub20. Could you compress one clip with it and tell me two things: does the result look right, and which graphics card do you have? Then in Settings, at the very bottom, press "Copy diagnostics" and paste that to me. It shows the video's file name and folder, so pick a clip where that's fine. Should take five minutes.
> https://github.com/Y4dd/Sub20/releases/latest

## 2. A Discord server you're in

Read the server's rules first. If self-promotion has a channel, use it; if you aren't sure, ask a moderator.

> I made a free app for getting clips under Discord's upload limit: drop a video in, drag two handles to trim it, pick a size, and paste the result here. It's called Sub20, it's open source, and nothing gets uploaded anywhere.
>
> Before I call it 1.0 I need a few people to try **one clip**, about five minutes. I've only tested it on NVIDIA, so **AMD and Intel** cards help most.
>
> 1. Download it: https://github.com/Y4dd/Sub20/releases/latest (the table at the top says which file)
> 2. Compress one clip and check that it looks right.
> 3. In Settings, at the very bottom, press "Copy diagnostics" and send me that with a yes or no. It includes the video's file name and folder, so have a look before you paste it in public.
>
> Windows will warn you because it isn't code-signed: More info, then Run anyway. There's a Linux version too, but nobody has tested it yet, so tell me if it even opens.

## 3. A "help wanted" issue on GitHub

Strangers have already picked up issues here and had their changes merged, so this has the best record so far. Opened 2026-12-22: [Y4dd/Sub20#8](https://github.com/Y4dd/Sub20/issues/8).

**Title:** Does Sub20 encode on your Intel or AMD graphics card?

> **Where:** Sub20 0.9.7 or later, on a computer with an Intel or AMD graphics card.
>
> **What happens:** nobody has seen these encoders finish a job in Sub20. Only NVIDIA has been tried. If one fails, the CPU takes over, so nothing is lost, but it's slower.
>
> **What to do:** compress one clip with H.264. Check that it looks right. In Settings, press "Copy diagnostics" at the very bottom.
>
> **Done when:** you've posted the diagnostics (your home folder is hidden in them, but the video's file name and folder aren't), whether it said "Compressing on the Intel GPU", "AMD GPU" or "CPU" while it ran, and whether the picture was right. A failure is just as useful as a success.

## When someone answers

- Thank them, and paste what they sent to the Main Agent. A bug becomes a GitHub issue.
- Ask: "Can I quote you, and how big was the clip before and after?" Nothing goes on the site without a yes.
- No answer after three days is normal. Don't chase.

## A subreddit

Not before 1.0. Reddit's rules couldn't be read for this file, and the weekly posts from 26 January cover it (`README.md`).
