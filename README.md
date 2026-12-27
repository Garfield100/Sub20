<p align="center"><img src="public/icon.svg" width="96" alt=""></p>

<h1 align="center">Sub20: video compressor for Discord clips</h1>

<p align="center">Trim a clip, pick a size, and Sub20 makes it fit Discord's upload limit: 20 MB unless you say otherwise. Free and open source, for Windows and Linux.</p>

<p align="center"><a href="https://github.com/Y4dd/Sub20/releases/latest"><img src="docs/img/download.svg" height="52" alt="Download Sub20"></a></p>

<p align="center"><a href="#install">Which file do I need?</a> · <a href="https://y4dd.github.io/Sub20/app/">Try it in your browser</a> · <a href="https://y4dd.github.io/Sub20/">Website</a> · <a href="https://y4dd.github.io/Sub20/guides/">Guides</a></p>

<p align="center"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/demo.webp"><source media="(max-width: 640px)" srcset="docs/demo-narrow.gif"><img src="docs/demo.gif" width="880" alt="Sub20 at work: a 248 MB game clip is trimmed with two yellow handles and compressed to 19.4 MB, then copied into a chat"></picture></p>

### Trim with two handles

Only the part between them is compressed. The line underneath says how it will look before you start.

<p align="center"><img src="docs/img/trim.gif" width="620" alt="Both trim handles dragged in on a 72-second clip, leaving 33.5 seconds marked Should look good"></p>

### Paste it into Discord

Press Ctrl+C when it's done and paste, or drag the file from the window into a channel.

<p align="center"><img src="docs/img/paste.webp" width="620" alt="A finished clip: 19.4 MB, down from 248 MB, beside a Copy button"></p>

### Never over the limit

Pick the size your account or server allows, or type your own. Every result is measured. One that's even a byte over is encoded again, and a file over the limit is never saved.

<p align="center"><img src="docs/img/sizes.webp" width="620" alt="The size picker: 20 MB Free, 50 MB Nitro Basic, 100 MB Server boost, 1 GB Nitro, or another size"></p>

### Do a whole batch

Drop in several videos or a folder, trim each one, then press Compress once.

<p align="center"><img src="docs/img/several.webp" width="620" alt="Three clips in the list: two compressing, one done at 19.4 MB"></p>

### Watch your clip folder

New clips join the list by themselves, ready to trim. When Sub20 finds the NVIDIA app's, Xbox Game Bar's or AMD Adrenalin's folder, one click watches it.

<p align="center"><img src="docs/img/watch.webp" width="620" alt="Folder watch switched on for the NVIDIA app's clip folder"></p>

### Also

- **Private:** no account, no upload, no ads. A result doesn't say where its video was filmed.
- **On your graphics card:** H.264, HEVC and AV1, or on the processor when the card can't.
- **Your mic is kept** when OBS or the NVIDIA app records it on its own track.
- **HDR clips** come out in ordinary colour, not grey.
- **Constant quality first, optionally:** try a quality-based encode before
  normal size fitting; an over-limit result falls back to the usual retries.
  [Details](docs/using-sub20.md#constant-quality-first).
- **Too long after all?** Cut a finished clip shorter without compressing it again.

[Everything else it does, and the keyboard shortcuts](docs/using-sub20.md)

## Install

Take the file for your system from the [latest release](https://github.com/Y4dd/Sub20/releases/latest). FFmpeg, which does the compressing, is built in. The smaller files with `without-FFmpeg` in their name are optional: they use the [FFmpeg](https://ffmpeg.org) on your computer, or offer to download it.

| Your system | The file that ends in |
| --- | --- |
| Windows (64-bit) | `-setup.exe` |
| Ubuntu, Debian, Mint | `.deb` |
| Fedora, openSUSE | `.rpm` |
| Other Linux | `.AppImage` |

**Windows warns you the first time.** Sub20 isn't code-signed yet; [signing is planned](https://y4dd.github.io/Sub20/code-signing/). When you see "Windows protected your PC", click **More info**, then **Run anyway**.

**Linux is untested:** the automated tests pass on it, but nobody has tried the installed app on a Linux desktop yet. If you do, please [say how it went](https://github.com/Y4dd/Sub20/issues/new/choose). Make the AppImage executable first: `chmod +x Sub20*.AppImage`.

There is no Mac app. [Sub20 Lite](https://y4dd.github.io/Sub20/app/), the browser version, is still being tested.

## Tested hardware

Sub20 has been used on Windows 11 with an NVIDIA RTX card. It can use AMD and Intel graphics too, but nobody has tried those yet; if a card fails, the processor takes over. [What has and hasn't been tested](docs/using-sub20.md#what-has-and-hasnt-been-tested)

## Contributing

Bug reports, results from AMD and Intel graphics, and pull requests are welcome: start with [CONTRIBUTING.md](CONTRIBUTING.md), which also covers building Sub20. Security problems go through [SECURITY.md](SECURITY.md). The road to 1.0 is in [PLAN.md](PLAN.md).

## Licence

[MIT](LICENSE): use it, change it and share it, for anything.

Sub20 is not affiliated with or endorsed by Discord. "Discord" names the service the size presets are made for.

Inspired by [8mb.local](https://github.com/JMS1717/8mb.local) by JMS1717.
