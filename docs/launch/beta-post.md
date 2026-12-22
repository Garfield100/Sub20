# The beta message

For finding testers before 1.0. **Send it once 0.9.7 is published**, not before: 0.9.6 keeps a clip's location in the compressed file. The wait for testers ends on 10 January 2027 with whatever has come in.

It asks for five minutes, not a week. Change anything that doesn't sound like you.

## 1. The two people who already used it

> hey, new version of Sub20 is out. could you run one clip through it and tell me if it looks right, and what graphics card you have?
> https://github.com/Y4dd/Sub20/releases/latest

## 2. A Discord server you're in

Read the server's rules first. If self-promotion has a channel, use it; if you aren't sure, ask a moderator.

> I got tired of trimming and re-encoding clips just to get them under Discord's limit, so I made an app that does both. It's called Sub20, it's free and open source, and your clips never leave your PC.
>
> Could a few of you try it on one clip? I've only tested it on NVIDIA, so AMD and Intel would help the most. Just tell me if it worked and what card you have.
>
> https://github.com/Y4dd/Sub20/releases/latest
> (Windows will complain that it isn't signed. Click More info, then Run anyway.)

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

- Thank them, then ask in a DM: "Could you open Settings, press Copy diagnostics at the very bottom and paste it here? It shows the video's file name and folder, so check you're fine with that." It says which encoder ran, which they can't always tell.
- Paste what they sent to the Main Agent. A bug becomes a GitHub issue.
- Ask: "Can I quote you, and how big was the clip before and after?" Nothing goes on the site without a yes.
- No answer after three days is normal. Don't chase.

## A subreddit

Not before 1.0. Reddit's rules couldn't be read for this file, and the weekly posts from 26 January cover it (`README.md`).
