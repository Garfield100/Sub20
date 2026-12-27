# Writers who cover small free tools

<!--
Numbers and where they come from:
- 740 MB and 2 min 20 s to 18.86 MB, `h264_nvenc`, first try, 5 to 9 s per clip on the owner's machine: docs/plans/record.md "Real clips" (14 November 2026).
- Free limit 20 MB: CLAUDE.md "Discord facts".
-->

**Status:** draft, not sent. **When:** this week (owner, 2026-12-23). About 5 minutes each, sent by you from your own address.

One article by a writer people already read can bring more than any post of yours, and it is the outside mention that code signing asks for. **Most won't answer.** Send each one once, don't chase, and never pay for a review.

Send them in this order. Write to one, read it over, then do the next.

| Who | Why them | How | Read |
| --- | --- | --- | --- |
| **Caschys Blog** (German) | On 1 November 2026 it covered [CompressO 4.0](https://stadt-bremerhaven.de/compresso-4-0-kostenloses-komprimierungs-tool-bringt-zielgroessen-watch-folder-und-menueleisten-drop/), a free compressor that had just gained target sizes | Email only: [its tips page](https://stadt-bremerhaven.de/tipp-senden/) gives one address for apps ("Deine App stellst du…") and another for news. Take the one for apps | its own page, 2026-12-23 |
| **MajorGeeks** (English) | A download site that tests what it lists, and lists LosslessCut | Email, to the address for "content and file submissions" on [its contact page](https://www.majorgeeks.com/content/page/aboutcontact_us.html) | its own page, 2026-12-23 |
| **Deskmodder** (German) | Writes about small Windows tools most weeks | [Its tip form](https://www.deskmodder.de/public/con_form/index.php) | its own page, 2026-12-23 |
| **Korben** (French) | Has covered a Linux app that compresses to a set size | [Its contact form](https://korben.info/contact/), which is said to have a field for a tool's link | a search summary only: the site refused automated reading |

Write in English to all four, not in a machine translation. Change anything in the message that isn't true of you.

## The message

**Subject**

```
Sub20: free, open-source app that trims a video and fits it under a size limit
```

**First line: use the one for the writer**

- Caschys Blog: `I saw your article on CompressO 4.0, so this may interest you too.`
- MajorGeeks: `I'd like to submit a free, open-source Windows program for your site.`
- Deskmodder: `A tip about a small free Windows tool. I made it myself.`
- Korben: `A tip about a small free, open-source tool. I made it myself.`

**The rest, the same for everyone**

```
I send a lot of game clips on Discord, where a free account takes 20 MB per file. I kept cutting and re-encoding clips by hand, and starting over when they came out too big. So I made Sub20, which does both.

You drop a video in, drag two handles to keep the good part, and pick a size. Sub20 works out the bitrate, encodes on the graphics card, and measures the result. If it lands over, it encodes again. A file over the limit is never saved. On my NVIDIA laptop, a 740 MB recording of 2 min 20 s came out at 18.86 MB in under 10 seconds.

It's free, MIT licensed, with no account, no ads and no upload. It runs on Windows and Linux, and there's a browser version to try without installing anything.

Three things to know: the Windows installer isn't code-signed yet, so Windows warns you the first time. I've only been able to test NVIDIA cards; the CPU takes over if an encoder fails. And the Linux version passes its automated tests, but nobody has tried the installed app on a Linux desktop yet.

Try it in the browser: https://y4dd.github.io/Sub20/app/
Website: https://y4dd.github.io/Sub20/
Download and source: https://github.com/Y4dd/Sub20/releases/latest
Pictures you can use: https://github.com/Y4dd/Sub20/tree/main/docs/img

Happy to answer any questions.
```

**For MajorGeeks, add at the end**

```
Name: Sub20
Version: 0.9.8
Licence: free, open source (MIT)
Systems: Windows 10 and 11 (64-bit), Linux
Direct download: https://github.com/Y4dd/Sub20/releases/download/v0.9.8/Sub20-0.9.8-Windows-x64-setup.exe
Checksums: https://github.com/Y4dd/Sub20/releases/download/v0.9.8/SHA256SUMS.txt
```

## If someone writes back

- Answer yourself, the same day if you can. If they found a bug, thank them and paste it to the Main Agent.
- If an article appears, write its link below. It is worth more later than the visitors it brings: SignPath asks for outside coverage.

## Left out

- **This Week in Rust:** closed to project links since August 2026; its editors pick from r/rust.
- **Console.dev** and **Changelog:** for tools whose users are developers.
- **gHacks** and **Neowin:** their pages refused automated reading, and no recent article on a tool this size was found.
- **Mado no Mori** (Japanese) takes makers' own tips by email, but Sub20 isn't in Japanese. Worth a try if the first four go well: [its guidelines](https://forest.watch.impress.co.jp/info/sakusya/sakusya3.html).

What happened:
