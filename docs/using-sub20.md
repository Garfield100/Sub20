# Using Sub20

The details behind the [README](../README.md). The website has
[guides](https://y4dd.github.io/Sub20/guides/) for the usual cases:
[compressing a video for Discord](https://y4dd.github.io/Sub20/guides/compress-video-for-discord/),
[Discord says your file is too large](https://y4dd.github.io/Sub20/guides/file-too-large/),
[NVIDIA Instant Replay clips](https://y4dd.github.io/Sub20/guides/nvidia-instant-replay/),
[iPhone videos](https://y4dd.github.io/Sub20/guides/iphone-video/) and
[HEVC files that may not play](https://y4dd.github.io/Sub20/guides/hevc/).

## From a video to Discord

1. Drop videos or a folder on the window, or click to choose them. You can
   also right-click videos in Explorer and choose **Compress with Sub20**,
   use **Open with** on any system, or start the app with files:
   `sub20 clip1.mp4 clip2.mov`. Videos opened while Sub20 is running join
   the open window.
2. For each video, drag the yellow handles to keep the part you want. The
   row under the timeline says what will come out and how it should look.
3. Click the size at the bottom left to change it (20 MB to start).
4. Press **Compress**. Each video shows its progress and can be canceled on
   its own; **Show log** opens what FFmpeg said.
5. When it is done, press Ctrl+C and paste into Discord, or drag the file
   from under the timeline into a channel.

The preview switches to the result so you can check it first. Its own
handles cut it shorter without compressing it again.

## Where results go

Results are saved next to the originals as `name-20mb.mp4`, or in one folder
you choose. To name a result yourself, double-click it in the list (or press
F2 or `r`); a finished file is renamed on disk. History lists what was
compressed and what it shrank to.

**Replace the original** (Settings, Where results go) puts the result where
the original was, under the original's name or the one you gave it, and moves
the original to the Recycle Bin (the Trash on Linux) so it can be put back.
The result is saved before the original is moved, so a failure never loses
either. If the video turns out to end early, its picture or sound stops before
the end, or a trim begins where the picture stands still, the original stays
where it is and the result is saved beside it. Watched folders always save beside the original.

## Options

- **Format:** H.264, HEVC or AV1. H.264 plays everywhere in Discord; the
  other two keep more detail but may not play on every device.
- **Resolution** is picked for you: when the limit is too tight for the
  source, the picture is scaled to the size that will look best. Trimming
  shorter never makes the verdict worse, and portrait videos are treated the
  same as landscape ones. You can also set it yourself.
- **Frame-rate cap**, **speed against quality**, and MP4 or MKV.
- A **fixed bitrate** ignores the size limit, and so does keeping only the
  sound.
- **Sound:** Opus, AAC or none, or keep only the sound. Every sound track is
  mixed into the result, so a microphone that OBS or the NVIDIA app recorded
  on its own track is kept.
- **Hardware decoding** asks FFmpeg for any decoder your graphics card has,
  and goes back to the processor if it fails.
- **Profiles** save a set of options under a name.

## Watching a folder

Turn on **Watch a folder** in Settings and each new clip joins the list,
ready to trim, or is compressed as it lands if you choose. On Windows, Sub20
offers the NVIDIA app's, Xbox Game Bar's and AMD Adrenalin's clip folders in
one click when it finds them. There it can also keep watching from the tray
after the window is closed, start in the tray when you sign in, and tell you
when a clip is added or compressed, never during a game. Clips it compresses
run at a lower priority than what you are doing. One that fails because the
disk is full or the results folder is gone is tried again the next time Sub20
starts, or when you change the watch's settings.

Videos that are in the folder when you choose it are skipped unless you say
otherwise under **Already there**, which you can do at any time. Before Sub20
compresses the videos it skipped, it asks. Once you say to skip them, they
stay skipped, also under a new name. Videos in subfolders count as already in the folder when you
switch on **Look inside subfolders too**.

## How it stays under the limit

- The bitrate is worked out from the size and the length you kept.
- Each result is measured. One that lands over, even by a byte, is encoded
  again at a lower bitrate, up to two more times.
- If a graphics card still can't get under, Sub20 tries a smaller picture
  where there is room for one, and then the processor takes over.
- A file over the limit is never saved, unless you chose a fixed bitrate or
  only the sound, which have none. If nothing fits, a message says what to
  change.
- If the sound would take more than about a third of the bitrate, it is
  lowered.
- The top effort setting uses the slowest preset and, on x264 and x265, two
  passes. It still aims at the size.
- 1 MB is 1024 × 1024 bytes, the unit Discord counts its limit in.

### Constant quality first

Enable **Options → More → Constant quality** and choose a CQ/CRF value from 1
to 51 (lower is better; 20 is the default) to try one quality-based encode
before the bitrate planner. Desktop and Lite stop an attempt once it exceeds
its size ceiling rather than waiting for an arbitrarily large result. On
desktop, when the source needs less than the target, the plan's lower expected
size is the ceiling. A result within the ceiling is kept, even when it is much
smaller than the limit. A miss is discarded and normal size fitting takes over
with its full retry budget, so a miss costs an extra encode. It is off by
default; fixed-bitrate and sound-only jobs ignore it. The normal fallback still
uses two passes at the top effort setting on x264 and x265.

Desktop CQ mappings currently cover x264, x265, SVT-AV1, AOM-AV1, NVENC, and
H.264/HEVC VAAPI. Other desktop encoders use the normal path directly rather
than guessing at unsupported flags. Lite passes the quantizer to Mediabunny
with a bitrate compatibility fallback; browser support varies. In both cases,
the finished file is measured and an over-limit result is never saved.

## Encoders and FFmpeg

Sub20 can encode with NVIDIA NVENC, Intel Quick Sync, AMD AMF, Windows Media
Foundation, Linux VAAPI, or the processor (x264, x265, SVT-AV1). Each one is
tested with a real encode at startup, and jobs use the best that works.

**Sub20** has FFmpeg built in and needs nothing else. **Sub20 without
FFmpeg** uses [FFmpeg](https://ffmpeg.org) 6 or newer, with `ffprobe`. It
looks on `PATH`, in the usual install folders, and in a folder you choose in
Settings. With none found, its first screen offers to download the same
FFmpeg the other kind carries, checked against a pinned SHA-256.

## Updates and checksums

Sub20 updates itself, each kind to its own kind, and every update is signed
with Sub20's own key. That is separate from the code signing Windows looks
for, which is planned. Each release lists its files' SHA-256 checksums in
`SHA256SUMS.txt`. There is no macOS version: 0.9.3 was the last.

## What has and hasn't been tested

**Windows 11 with an NVIDIA RTX card:** every test passes, with FFmpeg 9.0,
including encodes on the card. A release build has been installed, used and
updated. NVIDIA's H.264 encoder would not go below about 620 kbps on a busy
720p test clip, so when a limit is too tight for it Sub20 tries a smaller
picture (720p at the least) on the card, then the processor.

**Intel and AMD graphics, and Windows's and Linux's own encoders** (Quick
Sync, AMF, Media Foundation, VAAPI) use common FFmpeg settings, but only
their failure, and the fallback to the processor, has run so far.

**The installed Linux app is untested.** The automated tests, real FFmpeg
encodes among them, pass on Ubuntu, but nobody has tried the AppImage, deb or
rpm on a Linux desktop yet. Early in development the app was run on Linux
straight from its source, which says little about the packages.

## Keys

Vim motions work everywhere outside text fields, and a number in front
repeats one (`5l`, `3j`, `2G`). Press `?` in the app for this list.

| Keys | Does |
| --- | --- |
| `j` `k`, ↓ ↑ | Next or previous video |
| `gg` `G` | First or last video (`5G`: the fifth) |
| `h` `l`, ← → | Playhead back or forward 0.1 s |
| `b` `w`, `H` `L` | Playhead back or forward 1 s |
| `0` `$` | Playhead to the start or end of the kept part |
| `i` `o` (or `[` `]`) | Set the start or end at the playhead |
| Space | Play or pause the kept part |
| `r`, `cw`, F2 | Rename the result |
| `s` | Leave the video out of Compress, or include it again |
| `x`, `dd`, Delete | Remove the video from the list |
| `y`, Ctrl/⌘ + C | Copy the finished video, ready to paste into Discord |
| Ctrl/⌘ + Enter | Compress |
| `?` | Show this list |

With a trim handle focused, the arrow keys move it a tenth of a second
(a second with Shift), Page Up and Page Down a twentieth of the video, and
Home and End to the furthest it can go. On a finished MKV, the start handle
steps from keyframe to keyframe.
