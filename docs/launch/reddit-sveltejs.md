# r/sveltejs

<!--
Numbers and where they come from:
- WebView2 used 55% of a core during a compress with a width transition on the progress bar, 33% after moving it to transforms: CLAUDE.md "Interface decisions" ("Progress moves by transform").
- 10,500 planner cases compared between the mock and the Rust planner: CLAUDE.md "Interface decisions".
- Svelte 5 with runes, Vite, TypeScript; the Backend interface and its implementations: CLAUDE.md "Layers" and "Interface decisions".
-->

**Status:** draft, not posted. **When:** parked (owner, 2026-12-21); not on the calendar.

## Rules

**Not read for this draft.** Reddit refused automated access, so nobody here could read r/sveltejs's rules. Read them the week you post, quote the part on self-promotion here, and note the date.

> `[[RULES: the sentence(s) on self-promotion, quoted, from https://www.reddit.com/r/sveltejs/about/rules, read on DATE]]`

If the rules don't allow this post, don't post it.

## Title

```
A Svelte 5 interface for a Rust video engine: what I did about progress, a mock backend and keys
```

## Body

```
I built a desktop app that trims a video and compresses it under a size limit (for Discord's upload limit, mostly). The window is Svelte 5 with runes, in a Tauri 2 shell, and the engine is Rust driving FFmpeg. MIT, Windows and Linux. Sub20's automated tests pass on Linux, but nobody has tried the installed app on a Linux desktop yet. I'm sharing it here for the Svelte side, and I'd like to hear what you'd do differently.

Things I ended up doing:

- All state lives in one file. `Clip` is a class with `$state` fields, and the app talks to the outside through a single `Backend` interface. One implementation calls Tauri commands; another is a mock that invents clips and fakes encodes, so I can design and test the whole window in a browser with `npm run dev`, with URL flags that open particular states.
- The window's end-to-end tests run on that mock, driven by playwright-core on the system browser, headless, including an accessibility pass with axe-core. A spec compares the mock's planner with the Rust one over 10,500 cases so the mock can't quietly disagree with the real thing.
- Progress events arrive twice a second, and a width transition on the progress bar lays the page out every frame. WebView2 used 55% of a core during a compress; moving the bar to `scaleX` and `translateX` took it to 33%.
- Keyboard handling is one interpreter, with counts and two-key commands (`gg`, `dd`, `cw` wait a second for the second key). Plain letters are safe because the handler ignores keys typed into fields and keys while a sheet is open. A test checks the shortcuts sheet, the README's key table and the interpreter agree.
- The trim control is two handles on a filmstrip, and the same component trims the original before encoding and cuts the finished result afterwards. It takes plain props and an `ontrim`.

Feedback welcome on keeping the state in one big file.

Code: https://github.com/Y4dd/Sub20
```
