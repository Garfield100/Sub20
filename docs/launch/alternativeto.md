# AlternativeTo

<!--
Numbers and where they come from:
- The four Discord sizes: CLAUDE.md "Discord facts" and the size picker (docs/launch/reddit-discordapp.md lists their sources).
- The comparisons are the site's compare page (site/src/pages/compare/index.astro), which is checked against the app.
-->

**Status:** draft, not posted. **When:** this week (owner, 2026-12-23), ahead of 1.0, because the review queue is long. About 10 minutes.

## Rules

Read on 2026-12-23, in [its FAQ](https://alternativeto.net/faq/):

- You can add your own app. Sign up, verify your email, then choose **Suggest new application** in the menu at the top right. The FAQ doesn't ask makers to say so; say it anyway if the form has a place for it.
- An open beta is accepted; "Coming Soon", closed betas and Early Access are not. So call Sub20 released (0.9.8), which it is.
- The free queue holds several thousand apps and has no promised date. Paid review takes one or two business days. **Don't pay:** nothing waits on this.
- The description is in English, with no web links, email addresses or phone numbers. Links go in their own fields.
- It turns down apps that look the same as many others, so the description starts with what is different.
- Never ask anyone for likes.

## Fields

- **Name:** Sub20
- **Website:** `https://y4dd.github.io/Sub20/`
- **Source code:** `https://github.com/Y4dd/Sub20`
- **Licence:** open source (MIT), free
- **Platforms:** Windows and Linux. Not Mac. If the form offers "Online" or "Web", add it: Sub20 Lite runs at `https://y4dd.github.io/Sub20/app/`.
- **Icon:** `public/icon.svg` (square SVG, which the FAQ asks for)
- **Tags:** video compressor, video trimmer, Discord, file size, FFmpeg, GPU encoding
- **Short description:**

```
Trim a video and fit it under a file size limit, such as Discord's 20 MB.
```

- **Description:**

```
Sub20 is for one job: a clip that is too big to send. Drag two handles to keep the part you want, pick a size, and the result comes out under it.

You choose a file size, not a bitrate or a quality number. Sub20 works out the rest, measures the result, and encodes it again if it lands over. A file over the limit is never saved. The presets are Discord's upload limits (20 MB for a free account, 50 MB, 100 MB and 1 GB), and you can type any other size.

It takes several videos at once, can watch the folder your recorder saves to, and puts the finished file one Ctrl+C away from a chat. Videos are compressed on your own computer. There is no upload, no account, no watermark and no telemetry.

It encodes on the graphics card. Only NVIDIA's encoder has been tried so far; if an encoder fails, the CPU takes over. Sub20's automated tests pass on Linux, but nobody has tried the installed app on a Linux desktop yet.
```

- **Screenshots,** in this order:
  1. `site/src/assets/img/window.webp`, the whole window
  2. `docs/img/sizes.webp`, the size picker
  3. `docs/img/several.webp`, several clips at once

## Alternative to

Add these once the page exists, with **Contribute to this page**, then **Suggest Alternatives**. Each one is checked by the site.

- **8mb.video** and **compress.lol:** the same job in a browser. People looking to replace these are the ones most likely to want Sub20.
- **HandBrake:** the better tool for converting films or controlling every setting. It has no setting for a file size.
- **CompressO:** a free desktop video compressor.
- **LosslessCut,** if it's listed: it cuts without encoding, which is instant and loses nothing, but a cut of a high-bitrate recording can still be well over 20 MB.

What happened:
