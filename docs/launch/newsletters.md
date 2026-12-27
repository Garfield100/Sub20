# Two developer newsletters

<!--
Numbers and where they come from:
- 740 MB and 2 min 20 s to 18.86 MB, `h264_nvenc`, first try, 5 to 9 s per clip on the owner's machine: docs/plans/record.md "Real clips" (14 November 2026).
- Free limit 20 MB: CLAUDE.md "Discord facts".
- Issue counts, stars and forms: read on GitHub, 2026-12-23.
-->

**Status:** draft, not posted. **When:** this week (owner, 2026-12-23). Both are GitHub issues, posted from your account. About 5 minutes each.

Both are Chinese, both are free, and both invite makers to suggest their own open-source project. **The odds are low:** about 750 issues a month were opened at HelloGitHub and well over 1,000 at the weekly. It is still worth 10 minutes, because a tool much like Sub20 got into the weekly this way with a plain post.

Change anything that isn't true of you. If one is accepted, expect issues in Chinese on GitHub; answering in English is fine.

## 1. HelloGitHub (in English)

**Rules** (read 2026-12-23): projects on GitHub only, no copied descriptions, and check on [hellogithub.com](https://hellogithub.com) that it hasn't been suggested. Its [review standard](https://github.com/521xueweihan/HelloGitHub/issues/271) looks at the documentation and recent activity, and says stars are optional when you suggest your own project. It turns down kinds of project it already has many of, so the highlights say what is different.

**Where:** [the "Submit Project" form](https://github.com/521xueweihan/HelloGitHub/issues/new?template=submit-en.yaml). Fill in:

**Title of the issue**

```
[Open Source] Sub20: trim a video and fit it under a size limit
```

**Project URL**

```
https://github.com/Y4dd/Sub20
```

**Category:** Rust

**Project Title** (50 characters at most)

```
Trim a video and fit it under any size limit
```

**Project Description** (256 characters at most)

```
A desktop app for clips that are too big to send. Drag two handles to keep the good part, pick a size such as Discord's 20 MB, and the result comes out under it. Nothing is uploaded. The code shows a Rust engine driving FFmpeg behind a Svelte window.
```

**Highlights**

```
- It aims at a file size. Every result is measured, and one that lands over is encoded again at a lower bitrate. A file over the limit is never saved.
- Trimming and compressing happen in one window. HandBrake has no setting for a file size, and LosslessCut cuts without compressing.
- It encodes on the graphics card. On my NVIDIA laptop, a 740 MB recording of 2 min 20 s came out at 18.86 MB in under 10 seconds.
- You can try it in a browser without installing anything: https://y4dd.github.io/Sub20/app/
- I wrote up why NVENC misses the bitrate you ask for, and how to hit a file size anyway: https://y4dd.github.io/Sub20/exact-file-size/

Only NVIDIA's encoder has been tried so far. If an encoder fails, the CPU takes over. Sub20's automated tests pass on Linux, but nobody has tried the installed app on a Linux desktop yet.
```

**Example Code:** leave empty.

**Screenshots or Demo Videos**

```
![Sub20 trimming a clip and compressing it](https://raw.githubusercontent.com/Y4dd/Sub20/main/docs/demo.gif)
```

## 2. The weekly by Ruan Yifeng (in Chinese)

**Rules** (read 2026-12-23): its [README](https://github.com/ruanyf/weekly) invites articles, software and resources as GitHub issues. There is no form and no rule about your own projects.

**The Chinese was written by an agent and no Chinese speaker has checked it.** If you know one, ask them to read it first. The English below says the same, line by line.

**Where:** [a new issue](https://github.com/ruanyf/weekly/issues/new).

**Title**

```
【开源自荐】Sub20：剪出想要的片段，压到指定大小以内
```

**Body**

```
项目：Sub20
地址：https://github.com/Y4dd/Sub20
网页版（不用安装）：https://y4dd.github.io/Sub20/app/

一句话：拖动两个手柄剪出想要的片段，选一个大小，压出来的文件不会超过它。

我经常把游戏录像发到 Discord，免费账号每个文件最多 20 MB。以前每次都要先剪辑再压缩，压完发现超了还得重来。所以我做了 Sub20，把这两步放在同一个窗口里。

- 默认 20 MB，也可以自己填别的大小。
- 每个结果都会实际测量，超了就降低码率重新压缩。超过上限的文件不会保存。
- 用显卡编码。在我的 NVIDIA 笔记本上，一段 2 分 20 秒、740 MB 的录像压到了 18.86 MB，用时不到 10 秒。
- 视频在自己的电脑上处理，不上传，也不用注册。
- MIT 协议，用 Rust、Tauri 和 Svelte 编写，调用 FFmpeg。

目前的不足：界面只有英文。显卡编码只在 NVIDIA 上试过，编码器出错时会改用 CPU。Linux 版通过了自动测试，但还没有人在 Linux 桌面上试过安装版。Windows 安装包没有代码签名，第一次运行时系统会提示。

我还写了一篇英文文章，讲 NVENC 为什么达不到设定的码率，以及怎样把视频压到指定大小：https://y4dd.github.io/Sub20/exact-file-size/

![Sub20](https://raw.githubusercontent.com/Y4dd/Sub20/main/docs/demo.gif)
```

**What it says in English**

> **Open source, my own project. Sub20: cut out the part you want and compress it under a set size**
>
> Project, address, browser version (nothing to install).
>
> In one sentence: drag two handles to cut out the part you want, pick a size, and the file that comes out won't be over it.
>
> I often send game recordings to Discord, where a free account takes 20 MB per file at most. Every time, I had to cut first and compress after, and start again when the result was over. So I made Sub20, which puts both steps in one window.
>
> - 20 MB by default, or type another size.
> - Every result is measured. One that is over is compressed again at a lower bitrate. A file over the limit is not saved.
> - It encodes on the graphics card. On my NVIDIA laptop, a 740 MB recording of 2 min 20 s came out at 18.86 MB in under 10 seconds.
> - The video is handled on your own computer. No upload, no account.
> - MIT licence, written in Rust, Tauri and Svelte, driving FFmpeg.
>
> What's missing so far: the window is in English only. Graphics card encoding has only been tried on NVIDIA, and the CPU takes over when an encoder fails. The Linux version passes its automated tests, but nobody has tried the installed version on a Linux desktop. The Windows installer isn't code-signed, so Windows warns you the first time.
>
> I also wrote an article in English on why NVENC doesn't reach the bitrate you set, and how to compress a video to a set size.

What happened:
