# Launch drafts and calendar

Drafted 2026-12-09 for P4-T3 (plan 5's 5.7 and 5.8), against the app as of 0.9.6. **Nothing here has been posted.** You read each draft and post on the calendar's days. Everything is written in your voice, first person, as a person and not as an advert; change anything that doesn't sound like you, and cut any line about you that isn't true. **Show HN is the exception:** Hacker News bans generated text, so [`show-hn.md`](show-hn.md) is a sheet of facts and you write the post.

[`beta-post.md`](beta-post.md) comes before all of this, so it isn't on the calendar.

## Before you post anything

1. Search every file for `[[`. Each is a placeholder that something unfinished fills in. **None may be left when you post.**
2. For a Reddit or Product Hunt draft, read that place's rules the week you post and fill in its Rules block. They weren't read for these drafts: those sites refused automated access, and rules read now would be stale by the day you post anyway. Hacker News's rules were read on 2026-12-21 and the awesome lists' on 2026-12-09. Both are quoted in their files, each with its link.
3. Reread the facts against the app as released: a draft is only as true as the build it describes.

## Posting on Reddit

Read on 2026-12-25 from other sites, because Reddit's own pages refuse automated access. Sharing your own app isn't against Reddit's rules in itself; each subreddit's moderators decide, so nothing here is a guarantee.

- **Use your oldest account, and comment from now on** about other things. A new or empty account that opens with a link looks like spam: [one developer's were banned](https://zeli.app/story/49986223), and even 1,000 karma didn't save a later post.
- **Write every post yourself.** The Reddit drafts here were written by an agent, so use them as notes and don't paste them. Text that reads as AI-written gets removed in some places. If someone asks whether AI helped build Sub20, say yes.
- **Say "I made this"** at the start.
- **Ask the moderators first** when the rules are unclear or can't be found. For example: "I made a free, open-source app that trims clips and gets them under Discord's size limit. No ads, no account. Would one post about it be OK here, and is there a flair or day I should use?"
- **One subreddit a week, each post written for that place.** The same post in several reads as spam.
- **Never use a second account** to get around a ban: it [can get you suspended from all of Reddit](https://redditlurk.com/guides/reddit-rules-on-promotion/).

| Placeholder | What fills it | Comes from |
| --- | --- | --- |
| `[[RULES]]` | the place's rule on self-promotion, quoted, with the date you read it and a link | you, the week you post |
| `[[METRIC]]`, `[[ORDER]]` | a number about the repository, and where a line sorts in a list | GitHub, or `npm run stats` once P4-T4 has built it; the list itself, that day |
| `[[BEFORE MB]]`, `[[AFTER MB]]`, `[[TITLE]]` | the sizes and the time in the demo | P4-T5's animation |
| `[[GAME]]`, `[[CLIP FACT]]`, `[[OWNER]]` | what only you can say: the game, a clip's real figures, your own reason | you |

The site's address is `https://y4dd.github.io/Sub20/` for 1.0 (owner, 2026-12-09), and is written into the drafts.

## What no draft says

- Anything about signing. 1.0 ships unsigned (owner, 2026-12-09), and no application for signing has been made (2026-12-21). The one place it appears is the Show HN file's "If asked" list, for someone who asks why Windows warns.
- That Intel, AMD or VAAPI encoders are verified. The posts say only NVIDIA's encoder was tried, and that the CPU takes over when an encoder fails.
- That Linux has been tried. Every post that offers it says: "Sub20's automated tests pass on Linux, but nobody has tried the installed app on a Linux desktop yet."
- That there is a macOS desktop app. There isn't (0.9.3 was the last).
- Anything Phase 5's gate holds back, including the planner's WebAssembly build, so the engineering drafts leave it out.
- Another project as Sub20's inspiration, or as what it follows or derives from. The README's one Licence line is the only mention, by your decision. If someone asks, point at that line; don't bring it up.
- A promise of how often releases come (owner, 2026-12-09: none is promised).
- A number that isn't in `docs/plans/record.md` or `CLAUDE.md`, or a quote nobody gave. Each draft lists its figures and where they come from in a comment at the top. Figures from generated clips are called generated: the hour of 1080p60, the busy 720p30 clip behind the 620 kbps floor, and the test clip behind the 24.7 s and 18.2 s.

## The posts

| File | Where | Audience |
| --- | --- | --- |
| [show-hn.md](show-hn.md) | Hacker News | engineers: how a size target is hit (facts only; you write it) |
| [reddit-rust.md](reddit-rust.md) | r/rust | how the engine is built |
| [reddit-sveltejs.md](reddit-sveltejs.md) | r/sveltejs | a Svelte 5 app that drives a Rust engine |
| [reddit-tauri.md](reddit-tauri.md) | r/tauri | what a real Tauri 2 app ran into |
| [reddit-software.md](reddit-software.md) | r/software | people who need the job done |
| [reddit-sideproject.md](reddit-sideproject.md) | r/SideProject | other makers: feedback on the app |
| [reddit-coolgithubprojects.md](reddit-coolgithubprojects.md) | r/coolgithubprojects | a short repository post |
| [reddit-discordapp.md](reddit-discordapp.md) | r/discordapp | people hitting the upload limit |
| [reddit-game-communities.md](reddit-game-communities.md) | the games you play | a template, one community at a time |
| [alternativeto.md](alternativeto.md) | AlternativeTo | people comparing tools |
| [newsletters.md](newsletters.md) | two developer newsletters, as GitHub issues | developers who read Chinese |
| [blogs.md](blogs.md) | writers who cover small free tools | people who read about tools |
| [product-hunt.md](product-hunt.md) | Product Hunt | a maker launch |
| [awesome-svelte.md](awesome-svelte.md) | pull request | a good fit |
| [awesome-rust.md](awesome-rust.md) | pull request | only once the repository has the stars or downloads the list asks for |
| [awesome-ffmpeg.md](awesome-ffmpeg.md) | pull request | an unclear fit; read the file first |
| [awesome-tauri.md](awesome-tauri.md) | none | the list no longer takes applications |
| [video-pc.md](video-pc.md) | short video | the PC script (the phone videos are dropped) |

## The calendar

One post a week, small places first, from two weeks after 1.0.0 is out (owner, 2026-12-21, in place of 17 days in a row). It fits two 15-minute sittings a week: one to post, one to answer. **A slipped week moves everything after it by a week.** 1.0.0 is planned for Tuesday 12 January 2027.

Rules for every post:

- Read the place's rules first, and follow them over anything written here. Where they forbid the post, skip it.
- Never ask anyone to upvote or comment.
- A post that is removed isn't posted again. Read the reason and ask the moderators.
- Write what happened under each entry, including the quiet ones: the look back on 4 March is decided from it.

### 23 to 31 December: AlternativeTo, the newsletters and the blogs

Moved ahead of 1.0 (owner, 2026-12-23): AlternativeTo takes open betas and its queue is long, and a writer needs weeks too. [alternativeto.md](alternativeto.md) first, then [newsletters.md](newsletters.md), then [blogs.md](blogs.md). None needs a thread kept open.

What happened:

### 18 to 24 January: the awesome-svelte pull request

[awesome-svelte.md](awesome-svelte.md). It needs no thread kept open.

What happened:

### Wednesday 27 January: r/software, or one game community

[reddit-software.md](reddit-software.md) or [reddit-game-communities.md](reddit-game-communities.md), whichever's rules allow it. A Wednesday, because r/software's rules name that day for posts about your own software (its file has the details).

What happened:

### Tuesday 2 February: r/tauri or r/rust

[reddit-tauri.md](reddit-tauri.md) or [reddit-rust.md](reddit-rust.md). One of them.

What happened:

### Tuesday 9 February: Show HN, on two conditions

[show-hn.md](show-hn.md). Only with a free hour that day, and an account Hacker News lets post one. Otherwise skip it.

What happened:

### Tuesday 16 February: r/discordapp, or a game community

[reddit-discordapp.md](reddit-discordapp.md) or [reddit-game-communities.md](reddit-game-communities.md).

What happened:

### Tuesday 23 February: r/SideProject

[reddit-sideproject.md](reddit-sideproject.md). The surest to be allowed, so it can also take the place of any earlier post whose rules say no.

What happened:

### Thursday 4 March: look back

No post. Read `npm run stats` and the entries above, then go on or stop.

What happened:

### Parked

Not on the calendar: [r/sveltejs](reddit-sveltejs.md), [r/coolgithubprojects](reddit-coolgithubprojects.md), [Product Hunt](product-hunt.md), the [short video](video-pc.md), [awesome-rust](awesome-rust.md) (it asks for 50 stars) and [awesome-ffmpeg](awesome-ffmpeg.md).

**Dropped:** r/opensource (owner, 2026-12-25). Since October 2026 it [bars projects made with AI](https://runtimewire.com/article/r-opensource-bars-ai-projects-and-requires-a-year-of-maintenance-for-promotion), and asks for a year of upkeep and several contributors. Its draft is in git's history.

## The links

- Repository: `https://github.com/Y4dd/Sub20`
- Latest release: `https://github.com/Y4dd/Sub20/releases/latest`
- Site: `https://y4dd.github.io/Sub20/`
