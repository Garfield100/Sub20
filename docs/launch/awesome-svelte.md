# Pull request to awesome-svelte

<!--
Numbers and where they come from: none. The description is what the README says Sub20 is; "Svelte 5" and "Tauri 2" are from CLAUDE.md's project config.
-->

**Status:** draft, not posted. **When:** 18 to 24 January 2027. **Fit:** good. The list has an "Application Examples" section with a "Desktop" part, and its entries on 2026-12-09 included apps made with Svelte 5 and Tauri 2.

## Rules

Read on 2026-12-09 from `https://github.com/TheComputerM/awesome-svelte/blob/main/CONTRIBUTING.md` (the file is seven short steps, summarised here, not copied):

1. Fork the repository.
2. Add the project to `README.md` in the most appropriate field; the description starts with a capital letter and ends with a full stop. The format is `- [Project Name](Project URL) - A sentence that describes your project and what makes it different from others.`
3. Commit with the message `Add {project name}`.
4. If no field fits, open an issue.
5. Describe in at least one sentence why you think the project is awesome.
6. Make the pull request.

Read the file again the day you post; if it changed, it wins.

## The entry

Under **Application Examples → Desktop** in `README.md`. On 2026-12-09 that list was not in alphabetical order, so add the line at the end and let the maintainers move it.

```
- [Sub20](https://github.com/Y4dd/Sub20) - Desktop app that trims a video and compresses it under a file size limit, with a Svelte 5 interface in a Tauri 2 shell over a Rust and FFmpeg engine.
```

## The commit and the pull request

Commit message:

```
Add Sub20
```

Pull request title: `Add Sub20`. Body, the one sentence the guide asks for:

```
Sub20 is a desktop app with a Svelte 5 window over a Rust engine in a Tauri 2 shell: two-handle trimming on a filmstrip, a size picker, and a queue with live progress, MIT licensed, with its end-to-end tests in the repository. What sets it apart in this list: the interface is Svelte, but the work is done by a native FFmpeg process driven from Rust.
```
