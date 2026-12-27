# Changelog

What changed in each release. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Optional constant-quality first encoding on desktop and Lite. Enable it in
  Options and choose a CQ/CRF value from 1 to 51. Attempts that exceed their
  size ceiling are stopped and fall back to normal size fitting with its full
  retry budget. It is off by default, and the chosen slider value is kept while
  it is off.

## [0.9.8] - 2026-12-23

### Fixed

- A video whose file ends early, such as a copy or a download that stopped,
  is no longer replaced or put in the Recycle Bin after compressing. The
  part that can be read is saved, and Sub20 says how much is missing. If
  none can, the job fails instead of saving an empty video.
- The same goes for a video whose picture stops while its sound goes on, or
  the other way round. A muted clip whose sound ran on is no longer said to
  end early.
- Replace no longer puts the original in the Recycle Bin when a trim begins
  where the video stands still or is damaged. The result may start with the
  wrong picture there, so Sub20 says so and keeps the original. It also keeps
  it when a trim ends in a damaged part and comes out short.
- Replace no longer puts the original in the Recycle Bin when the trimmed
  result has sound but no picture, which could happen inside a stretch where
  the picture stands still for a long time.
- Six choices in Settings are saved now. "Videos at once" and, for a watched
  folder, "Already there", both waiting times, "Profile" and "Originals"
  showed what you picked but never kept it.
- "Already there" works for a folder that is already watched. Choosing
  "Compress those too" or "Put those on the bench too" takes up the videos
  the watch had skipped. Sub20 asks before it compresses them, and choosing
  "Skip" again before you answer leaves them alone.
- When the folder watch is switched off and on, more than five new clips are
  asked about, as when Sub20 starts. They used to start at once, even if
  Sub20 was still asking about them.
- Switching on "Look inside subfolders too" for a watched folder no longer
  starts the videos already in the subfolders. They count as already there, so
  "Already there" decides: skipped, put on the bench, or compressed once you
  say yes. The same goes for videos in a results folder inside the watched one
  when you choose another place for the results.
- "Skip them" holds when the watched folder can't be reached at that moment,
  such as an unplugged drive. Those videos used to start once the folder was
  back.
- The folder watch no longer takes videos it skipped for new ones when they
  are renamed, alone or with their folder. The same goes for Sub20's own
  results while the history is on. It asks first about more than five videos
  that turn up when a folder or drive comes back, and about whatever a folder
  already holds, however few videos that is, also when you go back to a folder
  you watched before.
- Originals in the watched folder go to the Recycle Bin only if "Originals"
  still says so when the video is done, and only if nothing was added to them
  since it started. One that grew stays, and is compressed again as a whole.
- The window no longer stays empty while FFmpeg is slow to start, which could
  last ten seconds or more. It opens at once, and videos added meanwhile are
  read as soon as FFmpeg answers.
- A video opened with Sub20 while it was still starting is no longer lost.
- Videos waiting in the list from last time are kept when FFmpeg is missing
  or doesn't start, and come back once it works. They used to be gone for
  good.
- Trimming a `.ts`, `.m2ts`, `.mts`, `.mpg` or `.vob` video no longer loses
  the picture at the start of the part you keep, which could be all of it near
  the end of the video. The still pictures and the strip under the video are
  right for these too.
- With two or more sound tracks, one that starts late or has a gap is now
  heard at the right time. It used to come out early. In Sub20 Lite, the
  other tracks no longer stop when the first one ends.
- When the disk is full, or the video or the results folder is gone, Sub20
  says so at once instead of trying again on the processor first.
- The folder watch no longer gives up on a video for good when the disk was
  full or the results folder was gone. It tries again the next time Sub20
  starts, or when you change the watch's settings.
- When FFmpeg was slow to list what it can do, Sub20 could take every encoder
  for missing, or leave HDR videos looking grey, until it was restarted. It
  asks again now.
- The bitrate shown before compressing is the one Sub20 plans for. For a clip
  already smaller than the size you pick it named a higher one.
- The fixed bitrate and the largest width and height in Options can be typed
  with a comma, as in 2,500. That used to be ignored without a word.
- In Sub20 Lite, the sound after a gap plays at the right time in videos with
  one sound track too. It used to come out early.
- Sub20 Lite reads the length of `.ts` videos correctly, and a trimmed one no
  longer opens with a moment of nothing.
- Sub20 Lite offers the same sizes as the app: 20, 50 and 100 MB and 1 GB. A
  list you changed yourself is kept. The same size saved twice no longer stops
  the size picker and Settings from opening.
- Sub20 Lite no longer shows a History button. It keeps no history.

### Changed

- Clips under 30 seconds compressed to H.264 on an NVIDIA graphics card need a
  second try less often, so most finish sooner.

## [0.9.7] - 2026-12-21

### Fixed

- **A result no longer says where its video was filmed.** Sub20 used to copy
  that from the original when it was there, along with the title, the track
  names and the chapters. Results made with 0.9.6 or earlier may still say
  it, including ones you have already sent. To get a file without it,
  compress the original again, or add the old result to Sub20 and compress
  that. Sub20 Lite had the same fault.
- Show log and Copy diagnostics leave those details out too. A log or
  diagnostics you pasted from an earlier version may still have them.
- **Originals deleted by the folder watch** (with "Delete them once the
  result is saved") go to the Recycle Bin or trash. They used to be deleted
  for good.
- A video with a sound track Sub20 can't read, such as the spatial one
  newer iPhones are reported to add, is compressed with the tracks it can
  read instead of failing. If there are none, it is saved without sound and
  the finished clip says so. Sub20 Lite too.
- A finished video is no longer lost when an antivirus or another program
  holds the file for a moment as it is saved: Sub20 tries again for about
  five seconds. Settings, history and the list of clips are saved the same
  way.
- Two videos finished at the same moment can't take the same name, so one
  no longer replaces the other. The same goes for originals the folder
  watch moves into "processed".
- On Linux, giving a result a name that differs from another file's only in
  capital letters no longer replaces that file.
- Quitting, or installing an update, waits until the unfinished files are
  gone. If Sub20 is killed or the power goes, they are removed at the next
  start, or a later one if a file is still in use.
- A video the folder watch was compressing when you quit, updated or pressed
  Cancel is compressed the next time Sub20 starts, or when you resume a
  paused watch. It used to be skipped for good.
- An update is downloaded before your videos are stopped, so a failed
  download no longer cancels them. 0.9.6 still does the installing of this
  one, so let your videos finish before you update.
- A damaged history is kept as `history.broken.json` instead of being
  written over.
- A download of FFmpeg that stops receiving anything gives up after 30
  seconds, so you can try again, and the screen for an FFmpeg that won't
  start says how to fix it.
- A size typed with a comma, such as 9,5, is taken, and so is one with MB or
  GB after it. A size Sub20 can't use stays in the field, with the reason
  under it.
- A result that isn't smaller than its source no longer says "down from".
- A trim handle stops at the other one instead of pushing it along.
- A video you open with Sub20 stays selected while the videos from last time
  come back.

### Changed

- A clip already smaller than the size you pick isn't padded out to fill
  it when it doesn't need the room. It can still come out larger than it
  went in, about twice as large or more, on some encoders, from HEVC or
  AV1 to H.264, or when it was already heavily compressed. The desktop app
  only, not Sub20 Lite.
- Videos need a second try less often with HEVC and AV1 on NVIDIA cards, and
  with H.264 and HEVC on the processor.
- When your graphics card can't make a file small enough and Sub20 picks the
  resolution, it tries a smaller picture on the card before it turns to the
  slower processor.
- AV1 compressed on the processor (SVT-AV1) uses more of the size you
  pick. Some clips, among them 2560×1600 recordings, came out at 60 to 70%
  of the size and now come out at about 90%.
- The size preset named Server boost is 100 MB, the most a boosted server
  takes, in place of 500 MB, which no server takes. A list you edited
  yourself is kept, and so is the one Sub20 Lite saved in your browser.
- In the video list, rows hold still while you trim, long names are cut in
  the middle so the date at the end shows, and the line above says how many
  videos are too long for the size.
- While several videos compress, the bottom bar shows how many are done, and
  only the video's own percentage is shown.
- Showing a video takes less memory: about 135 MB less with the game clip we
  measured. Sub20 Lite lets go of a result once you remove it.
- Easier by keyboard and with a screen reader: the focus outline shows over
  the video, on switches and in the time fields, the video list is one Tab
  stop, the status is spoken only when something changes, and Compress shows
  its shortcut.

### Added

- The folder watch offers AMD Adrenalin's clip folder, when it finds one,
  beside the NVIDIA app's and Xbox Game Bar's. Nobody has tried it on an AMD
  computer yet.

## [0.9.6] - 2026-11-22

### Added

- With **Keep watching when the window is closed** on, a notice says when
  the watch puts a video on the bench while the window is closed, and when
  videos that arrived while Sub20 wasn't watching wait for you to compress
  or skip them. Click it to open Sub20 on them. Like the other notices, it
  waits until you leave a game, and Settings → Folder watch can switch it
  off.
- When an update is out, the tray menu offers **Update to** the new
  version. It installs only when you choose it, asks first if videos are
  compressing, and Sub20 comes back in the tray afterwards. This works
  from the next update on, since the version doing the installing has to
  know how.
- Videos the folder watch compresses run at a lower priority, so a game
  or anything else you are doing comes first. Videos you compress
  yourself run as before.
- **Start in the tray when I sign in** (Windows, under Settings → Folder
  watch, with Keep watching on): Sub20 starts watching when you sign in,
  with no window. Uninstalling Sub20 removes it from the programs Windows
  starts.

## [0.9.5] - 2026-11-22

### Changed

- The folder watch puts new videos on the bench, ready to trim, instead
  of compressing them straight away. This applies to watches you already
  have too: to keep compressing new videos as soon as they arrive, switch
  on "Compress new videos straight away" under Settings → Folder watch.

### Added

- **Keep watching when the window is closed** (Windows, under Settings →
  Folder watch, off by default): closing the window leaves Sub20 in the
  tray, still watching. Click the icon to open it again; its menu has
  Pause watching and Quit.
- **Pause watching**, from the tray or from History, until you resume it
  or Sub20 starts again. Videos already compressing finish.
- The videos on the bench that aren't finished are kept, with their trim,
  name and "leave out", and are there again the next time Sub20 opens.
- Opening Sub20 while it is already running brings its window forward.

## [0.9.4] - 2026-11-15

### Added

- Checkboxes in the video list, shown when there is more than one video.
  Untick a video to leave it out of Compress, and use the box above the
  list to tick or clear them all.

### Removed

- The macOS app. 0.9.3 was the last version for macOS: it keeps working
  but gets no more updates. On a Mac, Sub20 Lite runs in the browser.

## [0.9.3] - 2026-11-15

### Changed

- Options lists H.264, HEVC and AV1 with where each plays in Discord:
  H.264 on every computer and phone (still the default), HEVC on most
  phones and newer computers, AV1 on computers but maybe not on phones.
  HEVC no longer says Discord won't play it, which wasn't true on every
  device. The options summary notes the same after HEVC and AV1.

## [0.9.2] - 2026-11-15

### Fixed

- Cutting a finished video starts exactly where the start handle is, not
  at the keyframe up to two seconds before it. The cut still copies the
  file without compressing it again. (In an MKV result the start still
  moves back to a keyframe; it used to go back one keyframe too far.)

## [0.9.1] - 2026-11-15

Fixes from the first days of the beta.

### Fixed

- An FFmpeg that is found but won't start no longer looks like a working
  one, which made every dropped video fail as unreadable. Sub20 now shows
  the FFmpeg screen, with where it found FFmpeg and why it didn't start,
  and offers the download; Copy diagnostics says the same.
- When cutting a finished video, the start handle follows the pointer
  smoothly instead of jumping two seconds at a time. A mark shows the
  keyframe the cut will start on, and the handle settles there when you
  let go.

### Changed

- Sub20 Lite writes results of 64 MB or more to the browser's own storage
  as they are made, instead of holding them in memory, so a 500 MB or 1 GB
  limit works on a phone.
- Sub20 Lite encodes the codec picked in Options (H.264, AV1 or HEVC) where
  the browser can, and a browser without H.264 falls back to AV1.

## [0.9.0] - 2026-11-15

The first public release. Sub20 trims your clips and fits each one under
Discord's limit, on your own graphics card, with nothing uploaded.

### Added

- **Cut a finished video shorter** without compressing it again: on
  Result, move its handles and press Cut. It takes a moment, loses nothing
  and only gets smaller. The start lands on the nearest keyframe before it,
  at most two seconds earlier.
- **Every sound track is mixed into one**, so a microphone that OBS or the
  NVIDIA app recorded on its own track is no longer lost. "Mix all sound
  tracks" in Options → More turns it off.
- **HDR videos** (HDR10 and HLG, from phones and games) are converted to
  ordinary colour, so they no longer come out grey. The stage says when a
  clip is HDR.
- **Watch a folder**: Settings offers the NVIDIA app's and Xbox Game Bar's
  clip folders in one click, and new clips are compressed as they are
  saved. The title bar says "Watching", History lists the watched clips
  with Open and Copy, and Windows tells you when one is ready, never during
  a game; clicking the notice opens the clip, ready to copy. When more than
  five clips arrived while Sub20 was closed, it asks once whether to
  compress them.
- **Open videos from the system**: right-click videos in Explorer and
  choose "Compress with Sub20", or use "Open with" on any system. Sub20
  doesn't make itself the default player, and videos opened while it runs
  join the open window.
- **Drop or choose a folder**, and the videos in it and its subfolders are
  added in name order, without Sub20's own results.
- **Leave a video out** of Compress without removing it: "Leave out" under
  its plan, or the `s` key.
- **Updates from inside the app**: Sub20 checks for a newer version when it
  opens (Settings → Updates turns that off), and the title bar says when
  one is out. Updates are signed.
- **Two downloads**: Sub20 with FFmpeg included, and Sub20 without FFmpeg,
  which offers to download it when the computer has none (checked against
  a pinned fingerprint before it is installed). The release notes open with
  a table of which file to take.
- **Copy diagnostics** (Settings, at the end) puts what a bug report needs
  on the clipboard, with your home folder hidden. Crashes are written to a
  log it includes.
- A failed video says what went wrong and what to do: the source was moved
  or deleted, the results folder is gone, the disk is full, the folder
  can't be written to, or the source can't be read (it may be damaged or
  still being recorded).
- Sub20 asks before quitting while videos are compressing.
- The options you last used are there again the next time Sub20 opens.
- A video too long for the size says how long a clip the size holds.
- Page Up and Page Down move a focused trim handle a twentieth of the video.
- A phone-sized layout: under 720 pixels the video list becomes a strip
  above the preview.
- Sub20 Lite, the same app in a browser at the website's `/app`, encoding
  on the browser's own graphics card with nothing uploaded. It can be
  installed, works offline, and on a phone hands the result to Discord with
  Share. Still being tested, so not announced yet.
- A website with the downloads, guides (a file too large for Discord,
  NVIDIA Instant Replay clips, iPhone videos, HEVC), a comparison with
  other tools, the privacy page and this changelog.

### Changed

- Sub20 is open source under the MIT licence.
- The size presets follow Discord's limits: 20 MB (free), 50 MB (Nitro
  Basic), 500 MB (a server boost) and 1 GB (Nitro). A list you edited
  yourself is kept.
- The result plays in the same player as the original, over a filmstrip of
  its own, so it can be sought.
- Results have a keyframe every two seconds, so they cut close to any point
  and seek better in Discord.
- HEVC says Discord won't play it in the chat, where you pick it and in the
  options summary.
- Sub20 builds its own FFmpeg, with only what it uses, and publishes its
  source code beside it, so the download with FFmpeg included is smaller.

### Fixed

- Adding many videos no longer leaves the list empty until the last one is
  read: they appear as they are read, and filmstrips fill in frame by frame.
- A settings file saved with a byte-order mark (as Windows PowerShell 5 and
  older Notepad save them) no longer resets every setting.
- The folder watch costs a tenth of what it did on a folder with thousands
  of clips, and the window does less work while compressing.
- Sheets keep keyboard focus inside and return it when closed; the size
  picker and the segmented choices work fully from the keyboard; the play
  button and the size limit are named by what they show, for voice control.

### For contributors

- CI on Windows, macOS and Linux: formatting, Clippy, the unit and
  end-to-end tests, the interface check and build, dependency advisories.
- A contributing guide, security policy, code of conduct, issue and pull
  request templates, and Discussions for questions.
- `npm run set-version -- <x.y.z>` sets the version everywhere it is written.
- The Sub20 Lite size test (`npm run dev`, then `/lite-lab.html`).

## [0.1.0] - not released

The first version, before any public release.

### Added

- Drop videos, trim each with two handles, pick a size, compress. Every
  result is measured and encoded again if it lands over the limit; a file
  over the limit is never saved.
- H.264, HEVC and AV1 on NVIDIA, Intel, AMD, Media Foundation, Apple and
  VAAPI hardware, or the CPU, with every encoder tested at startup and a CPU
  fallback mid-job.
- Size presets named after Discord's limits, 20 MB by default.
- Automatic resolution with a quality verdict before compressing. A shorter
  trim never gets a worse verdict.
- Copy a finished video (Ctrl+C) to paste into Discord, or drag it out of
  the window. The preview switches to the result.
- Rename a result from the clip list, before or after compressing.
- Replace the original: the result takes its place and the original goes
  to the Recycle Bin.
- Vim motions and a key sheet (`?`).
- Folder watch, history, saved profiles, the FFmpeg log for each job.
- A title bar drawn by the app on Windows.

[Unreleased]: https://github.com/Y4dd/Sub20/compare/v0.9.8...HEAD
[0.9.8]: https://github.com/Y4dd/Sub20/compare/v0.9.7...v0.9.8
[0.9.7]: https://github.com/Y4dd/Sub20/compare/v0.9.6...v0.9.7
[0.9.6]: https://github.com/Y4dd/Sub20/compare/v0.9.5...v0.9.6
[0.9.5]: https://github.com/Y4dd/Sub20/compare/v0.9.4...v0.9.5
[0.9.4]: https://github.com/Y4dd/Sub20/compare/v0.9.3...v0.9.4
[0.9.3]: https://github.com/Y4dd/Sub20/compare/v0.9.2...v0.9.3
[0.9.2]: https://github.com/Y4dd/Sub20/compare/v0.9.1...v0.9.2
[0.9.1]: https://github.com/Y4dd/Sub20/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/Y4dd/Sub20/releases/tag/v0.9.0
[0.1.0]: https://github.com/Y4dd/Sub20/commits/main
