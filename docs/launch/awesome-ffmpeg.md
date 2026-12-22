# Pull request to awesome-ffmpeg

<!--
Numbers and where they come from: none. The entry is the README's own description.
-->

**Status:** draft, not posted. **When:** parked (owner, 2026-12-21); not on the calendar. Later, and **only if you decide it fits.** The list's categories on 2026-12-09 were Docs, JavaScript, Native, Mobile, Tutorials and Community, which are for libraries, bindings and learning material. A finished desktop app has no obvious home there.

## Rules

Read on 2026-12-09 from `https://github.com/transitive-bullshit/awesome-ffmpeg/blob/master/contributing.md`, in short:

- "If you just created something, wait at least 7 days before submitting." Sub20 has existed far longer, but 1.0.0 is new: wait a week after it if in doubt.
- If it is similar to an existing project, argue how it's better.
- Search earlier suggestions first; one pull request per suggestion. Suggested packages should be tested and documented.
- The format is `[package](link) - Description.`, added at the bottom of the relevant category, linking to the GitHub repository.
- Short descriptions, starting with a capital, ending with a full stop, and not starting with "A" or "An".
- The pull request has a useful title and includes a link and why it should be included.
- "New categories or improvements to the existing categorization are welcome, but should be done in a separate pull request."

Read the file again the day you post.

## What to do about the fit

Open an issue first and ask whether a finished app belongs, and under which heading, rather than a pull request that might be turned down. If they say yes, or say where, use the entry below. If you'd rather not ask, skip this list; nothing else in the calendar depends on it.

## The entry

```
- [Sub20](https://github.com/Y4dd/Sub20) - Desktop app that trims a video and encodes it to a target file size.
```

Pull request title: `Add Sub20`. Body:

```
Sub20 is a desktop app that drives FFmpeg to encode a trimmed video to a target file size, measuring each result and encoding again if it is over. Windows and Linux, MIT, with the FFmpeg builds and their sources published with each release. Sub20's automated tests pass on Linux, but nobody has tried the installed app on a Linux desktop yet.
```
