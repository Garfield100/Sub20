---
name: Sub20
description: A dark cutting bench for getting clips onto Discord, where one yellow bracket marks what you keep.
colors:
  bench: "#15171c"
  surface: "#1c1f26"
  raised: "#252933"
  line: "#2f3440"
  line-strong: "#454c5b"
  text: "#eceef2"
  muted: "#9aa1ae"
  faint: "#6c7381"
  well: "#0b0c0f"
  ring-well: "#ffffff"
  on-well: "#ffffff"
  on-well-muted: "#c9cdd6"
  well-glass: "rgb(12 13 16 / 0.72)"
  well-glass-hover: "rgb(12 13 16 / 0.9)"
  trim: "#ffd02b"
  trim-ink: "#1c1600"
  trim-mark: "#ffd02b"
  trim-edge: "transparent"
  ok: "#6fd6a8"
  bad: "#ff8576"
  shade: "rgb(0 0 0 / 0.45)"
  bench-light: "#eceef2"
  surface-light: "#ffffff"
  raised-light: "#f4f5f8"
  line-light: "#dcdfe6"
  line-strong-light: "#b9bfcb"
  text-light: "#14161b"
  muted-light: "#596070"
  faint-light: "#858c9a"
  well-light: "#101216"
  trim-light: "#ffc61a"
  trim-mark-light: "#9a7000"
  trim-edge-light: "#9a7000"
  ok-light: "#08774a"
  bad-light: "#c43727"
  shade-light: "rgb(20 22 27 / 0.28)"
typography:
  display:
    fontFamily: "Bricolage Grotesque Variable, Hanken Grotesk Variable, system-ui, sans-serif"
    fontSize: "clamp(2rem, 5vw, 3.25rem)"
    fontWeight: 700
    lineHeight: 1
    letterSpacing: "-0.025em"
    fontVariation: "'wdth' 80"
  headline:
    fontFamily: "Bricolage Grotesque Variable, Hanken Grotesk Variable, system-ui, sans-serif"
    fontSize: "2.25rem"
    fontWeight: 750
    lineHeight: 1.1
    letterSpacing: "-0.02em"
    fontVariation: "'wdth' 78"
  title:
    fontFamily: "Bricolage Grotesque Variable, Hanken Grotesk Variable, system-ui, sans-serif"
    fontSize: "1.5rem"
    fontWeight: 600
    lineHeight: 1.15
    letterSpacing: "-0.012em"
    fontVariation: "'wdth' 88"
  title-sm:
    fontFamily: "Bricolage Grotesque Variable, Hanken Grotesk Variable, system-ui, sans-serif"
    fontSize: "1.125rem"
    fontWeight: 700
    fontVariation: "'wdth' 85"
  wordmark:
    fontFamily: "Bricolage Grotesque Variable, Hanken Grotesk Variable, system-ui, sans-serif"
    fontSize: "1.375rem"
    fontWeight: 800
    lineHeight: 1
    letterSpacing: "-0.03em"
    fontVariation: "'wdth' 76"
  body:
    fontFamily: "Hanken Grotesk Variable, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "0.84375rem"
    fontWeight: 400
    lineHeight: 1.45
    fontFeature: "tnum"
  button:
    fontFamily: "Hanken Grotesk Variable, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "0.9375rem"
    fontWeight: 650
    fontFeature: "tnum"
  label:
    fontFamily: "Hanken Grotesk Variable, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "0.75rem"
    fontWeight: 400
    lineHeight: 1.45
    fontFeature: "tnum"
  mono:
    fontFamily: "ui-monospace, SF Mono, Cascadia Mono, Menlo, Consolas, monospace"
    fontSize: "12px"
    lineHeight: 1.5
rounded:
  thumb: "4px"
  inset: "5px"
  field: "6px"
  handle: "7px"
  row: "8px"
  action: "10px"
  popover: "12px"
  pill: "999px"
  bar: "999px"
  bracket: "11px"
components:
  button-primary:
    backgroundColor: "{colors.trim}"
    textColor: "{colors.trim-ink}"
    typography: "{typography.button}"
    rounded: "{rounded.action}"
    padding: "0 22px"
    height: "44px"
  button-quiet:
    textColor: "{colors.text}"
    typography: "{typography.button}"
    rounded: "{rounded.action}"
    padding: "0 22px"
    height: "44px"
  button-quiet-hover:
    backgroundColor: "{colors.raised}"
  button-copy:
    textColor: "{colors.text}"
    rounded: "{rounded.action}"
    padding: "0 14px"
  button-copy-done:
    textColor: "{colors.ok}"
  link:
    textColor: "{colors.text}"
    typography: "{typography.body}"
  link-quiet:
    textColor: "{colors.muted}"
  icon-button:
    textColor: "{colors.muted}"
    rounded: "{rounded.field}"
    size: "32px"
  icon-button-hover:
    backgroundColor: "{colors.raised}"
    textColor: "{colors.text}"
  field:
    backgroundColor: "{colors.bench}"
    textColor: "{colors.text}"
    rounded: "{rounded.field}"
    padding: "0 10px"
    height: "34px"
  time-field:
    backgroundColor: "{colors.surface}"
    rounded: "{rounded.field}"
    padding: "0 8px"
    height: "30px"
    width: "9ch"
  segmented:
    backgroundColor: "{colors.bench}"
    rounded: "{rounded.row}"
    padding: "3px"
  segmented-option-checked:
    backgroundColor: "{colors.raised}"
    textColor: "{colors.text}"
    rounded: "{rounded.inset}"
    height: "28px"
  toggle-on:
    backgroundColor: "{colors.trim}"
    textColor: "{colors.trim-ink}"
    width: "34px"
    height: "20px"
  clip-row-selected:
    backgroundColor: "{colors.surface}"
    rounded: "{rounded.row}"
    padding: "8px"
  file-chip:
    backgroundColor: "{colors.surface}"
    rounded: "{rounded.action}"
    padding: "6px 10px 6px 6px"
  size-tile:
    textColor: "{colors.text}"
    rounded: "{rounded.action}"
    padding: "8px 12px"
  size-tile-current:
    backgroundColor: "{colors.trim}"
    textColor: "{colors.trim-ink}"
  size-picker:
    backgroundColor: "{colors.surface}"
    rounded: "{rounded.popover}"
    padding: "14px"
    width: "320px"
  sheet:
    backgroundColor: "{colors.surface}"
    width: "min(440px, 100vw)"
  trim-handle:
    backgroundColor: "{colors.trim}"
    rounded: "{rounded.handle}"
    width: "16px"
  trim-readout:
    backgroundColor: "{colors.trim}"
    textColor: "{colors.trim-ink}"
    rounded: "{rounded.field}"
    padding: "4px 9px"
---

# Design System: Sub20

## Overview

**Creative North Star: "The Cutting Bench"**

Sub20 is a dark workbench for one job: take a clip, mark what to keep, shrink it under a size, hand it on. The window is graphite (the background token is literally `bench`), the video sits in an even darker well, and almost nothing on screen has colour. The exception is the trim yellow. It draws the bracket that holds the kept range, and that bracket is also the empty-state drop target, the progress display and the app icon. Everything else stays neutral so the yellow keeps its meaning.

Density is that of a focused tool. One screen (title bar, clip list, stage, dock), sheets that slide in from the right for Options, Settings and History, and one primary button. Actions are named in words as underlined text links, not drawn as chrome. Type is quiet Hanken Grotesk with tabular figures, and Bricolage Grotesque is squeezed narrow for the few things that should be read first: the target size, the clip's name, the empty-state line.

Dark is the default because this is a place to look at video. Light follows the system and keeps the same structure, with a deep amber standing in wherever yellow has to read against white. The reasoning behind each rule lives in [src/CLAUDE.md, "Interface decisions"](src/CLAUDE.md#interface-decisions); this file records how the shipped window carries it out.

**Key Characteristics:**
- Graphite neutrals with a faint blue cast, layered by tone (bench, surface, raised, well), not by shadow.
- One reserved accent, the trim yellow, always with dark ink on it.
- Condensed display type for the few loud facts, and a calm 13.5px interface face with tabular figures.
- Text links for actions, one filled primary button, and small line icons.
- Motion that confirms (rise, slide, the bracket opening), with progress moved by transform.

## Colors

Cool graphite neutrals and a single saturated yellow, with a green and a coral kept for outcomes.

### Primary
- **Trim Yellow** (`trim`; `trim-light` in light): the kept range. It draws the timeline bracket and its handles, the empty-state bracket, the primary button, the selected clip's marker, switched-on toggles and ticked checkboxes. As built it also fills the progress bars, the current size tile and the timeline readouts, is `accent-color` for the native controls in Options and Settings, and is the focus ring in dark (`focus`, which is Ink in light; every ring uses it, the toggle's and the checkbox's included). Over the video well, near-black in both schemes, a ring is white with a dark keyline on each side (`ring-well`, `keyline-well`): the Original/Result switch and the timeline handles. Anything filled with it carries **Bracket Ink** (`trim-ink`, the same in both schemes).
- **Amber Mark** (`trim-mark`, `trim-edge`; `trim-mark-light`, `trim-edge-light`): yellow's companion. In dark the mark is the yellow itself and the edge is transparent. In light the mark becomes a deep amber for thin standalone marks: the selected-clip bar, keyframe snaps and the 3px outline round the whole window while files are held over a full list, and, as built, the rename field's border and the "soft" verdict dot. The edge gives a 1px inset amber outline to the yellow controls: the primary button, the timeline handles, the toggle track, the ticked checkbox and the current size tile.

### Secondary
- **Done Green** (`ok` / `ok-light`): a finished size, a "good" verdict, the live watch dot, Copied, and the file chip's hover border.
- **Coral** (`bad` / `bad-light`): errors, a "rough" verdict, warnings.

### Neutral
- **Bench** (`bench` / `bench-light`): the window ground, and also the fill of fields and the segmented control's track.
- **Surface** (`surface` / `surface-light`): the dock, the sheets, the selected clip row, the size picker and the file chip.
- **Raised** (`raised` / `raised-light`): hover fills, the checked segment, notices and the watch's pile question.
- **Well** (`well` / `well-light`): behind video and thumbnails. It stays near-black in light too, because it frames pictures.
- **Line** and **Line Strong** (`line`, `line-strong`, plus their light versions): hairlines and the borders of fields, tiles, the file chip and Copy. Hover moves a border from line to line-strong.
- **Ink**, **Muted Ink** and **Faint** (`text`, `muted`, `faint`, plus their light versions): text, secondary text, and marks that carry no words.
- **Shade** (`shade` / `shade-light`): the scrim behind a sheet.

### Named Rules
**The Earned Yellow Rule.** `trim` belongs to the bracket and the few things that share its meaning. [src/CLAUDE.md](src/CLAUDE.md#interface-decisions) names four: the bracket, the primary action, the selected-clip marker and switched-on toggles. Never use it for decoration, headings or a second accent.

**The Amber Companion Rule.** A thin standalone mark in yellow (a marker bar, a snap line, a dot, a field border) uses `trim-mark`, and a yellow control carries a `trim-edge` inset outline, so both read on the light ground. The timeline's top and bottom bars stay plain `trim` while it can be trimmed. The progress fills (the dock's bar, the FFmpeg download's bar), the timeline readout and the empty-state grips carry the edge; a row's 3px progress meter is a thin mark, so it uses `trim-mark`; and a busy or finished bracket, faded in dark, turns to `trim-mark` in light, where faded yellow was lost (P2-T6).

**The Faint Is Not For Words Rule.** `faint` is for marks, the drag grip and struck-through choices only. Text that carries meaning is `muted` or stronger, at least 4.5:1 in both schemes.

## Typography

**Display Font:** Bricolage Grotesque Variable (fallbacks: Hanken Grotesk Variable, system-ui), bundled through fontsource with its width axis.
**Body Font:** Hanken Grotesk Variable (fallbacks: system-ui, -apple-system, Segoe UI), bundled.
**Mono Font:** the system monospace stack, for the FFmpeg log (and, as built, the install commands on the FFmpeg screen).

**Character:** A narrow, slightly quirky grotesque for the few facts that matter, set beside a plain, even interface face. The display face is always narrowed through `font-stretch`, never set at its full width.

### Hierarchy
- **Display** (700, `clamp(2rem, 5vw, 3.25rem)`, line height 1, width 80%): the empty-state line inside the drop bracket. It appears only there.
- **Headline** (750, 2.25rem, width 78%): the target size in the dock, "the number everything else answers to". The FFmpeg screen's heading uses the same size at width 85%.
- **Wordmark** (800, 1.375rem, width 76%, tracking -0.03em): "Sub20" in the title bar, with its "20" at 500 in muted.
- **Title** (600, 1.5rem, width 85–88%): the stage's clip name and each sheet's heading.
- **Title Small** (600–700, 1.125rem, width 85–88%): size tiles, the batch count, Settings' section headings.
- **Body** (400, 0.84375rem, line height 1.45, tabular figures): everything else. Names in lists are 550 and plan values 650.
- **Button** (650, 0.9375rem): the primary and quiet buttons.
- **Label** (0.75rem): second lines, tier badges, captions, key hints and hints. As built, the keys sheet's group headings are the one uppercase label.
- **Mono** (12px, line height 1.5): the FFmpeg log in the stage's well.

### Named Rules
**The Squeezed Display Rule.** Bricolage appears only narrowed (76–88% width) and only for the size figure, the wordmark, titles and the empty-state line. Interface text is never set in it.

**The One Loud Number Rule.** On a working screen the largest type is the target size in the dock. Nothing else competes with it.

**The Tabular Rule.** Figures are tabular everywhere (`tabular-nums` on `body`), so times, sizes and counts don't shift while they change.

## Layout

One screen in a CSS grid. A 44px title bar runs across the top. Under it sit a 264px clip list and the stage beside it (`minmax(0, 1fr)`), and the dock spans the foot with `12px 24px 14px` of padding and a top hairline. With no clips the grid collapses to the title bar and the drop stage. Sheets are fixed to the right edge, `min(440px, 100vw)` wide, over a scrim.

Spacing is a set of literal values on a rough 2–4px step, with no scale variable: gaps of 6, 8, 10, 12, 14, 16, 18, 20, 24 and 28px; the stage is padded `6px 24px 14px` with 16px insets inside it; sheet bodies are padded `4px 24px 32px`. Controls sit on fixed heights: 28px (segments, row actions), 32px (icon buttons), 34px (fields, toggle rows), 36px (the options summary) and 44px (primary actions and the stage's under-row).

Under 720px the list becomes a horizontal strip over the stage, the dock wraps, and the stage clips its overflow, so the trim handles' grab areas can't widen the page. Under 480px Options stacks its labels.

**The One Screen Rule.** New features become a sheet, a stage state or a link on the existing screen, never a second screen or a page.

## Elevation & Depth

The window is flat and tonal: depth comes from bench, surface and raised, with hairline borders and the near-black well. Shadows appear only on layers that float over the window, plus two functional glows on the timeline. The transport and the Original/Result switch, laid on video, use a dark translucent fill with an 8px backdrop blur.

### Shadow Vocabulary
- **Popover lift** (`box-shadow: 0 18px 50px -12px rgb(0 0 0 / 0.55)`): the size picker.
- **Notice lift** (`box-shadow: 0 12px 32px -10px rgb(0 0 0 / 0.5)`): notices and the watch's pile question.
- **Encode front** (`box-shadow: 0 0 12px 1px var(--trim)`): the moving edge of the encode across the kept range.
- **Playhead keyline** (`box-shadow: 0 0 0 1px rgb(0 0 0 / 0.5)`): the white playhead, so it shows over any frame.
- **Yellow edge** (`box-shadow: inset 0 0 0 1px var(--trim-edge)`): the yellow controls (primary button, timeline handles, toggle track, current size tile; the checkbox uses a border). It is invisible in dark and amber in light.

### Named Rules
**The Floating-Only Shadow Rule.** A surface gets a drop shadow only when it floats over the window (a popover or a notice). Rows, tiles, the dock and sheets stay flat: sheets get a left border and the scrim.

## Shapes

Corners are rounded by role rather than from a single scale (see [src/CLAUDE.md](src/CLAUDE.md#interface-decisions), "corner radii differ by role"). The code writes them as literals, recorded in `rounded`:

- **Thumb** (4px): thumbnails, the filmstrip, inline `code`, checkboxes and the focus ring's own corners.
- **Inset** (5px): a shape inside another, such as the checked segment, the file chip's thumbnail and key caps.
- **Field** (6px): fields, small icon buttons and the timeline readout.
- **Handle** (7px): the outer corners of the timeline's trim handles. The empty-state bracket is larger: its grips use 10px, and the bracket itself 11px, so its corners follow the grips' outer edge.
- **Row** (8px): clip rows, title-bar tools, the segmented track and the options summary.
- **Action** (10px): the primary and quiet buttons, Copy, the file chip, size tiles, the video well and notices.
- **Popover** (12px): the size picker.
- **Pill** (999px, or half the height): the tier badge, the watch status, the video transport (16px on 32px) and toggle tracks. Dots are circles.
- **Bar** (half the thickness, written 999px): the thin bars and lines, whose ends are round: the progress bars (6px), the selected-clip marker, the grip lines, the keyframe snap and the playhead.

The recurring silhouette is the bracket: two solid end caps rounded on their outer side only, joined by top and bottom bars, with a short dark grip line in each cap.

## Components

### Buttons
Few, and most of them are words.
- **Primary:** Trim Yellow with Bracket Ink, 44px tall, `0 22px`, Action radius, Button type. It appears once per state: Compress in the dock, Download FFmpeg on the first screen. Hover brightens it (`filter: brightness(1.07)`); press scales it to 0.98 over 120ms.
- **Quiet (as built):** the same size with a Line Strong border and no fill; the hover fill is Raised. It is used for "Cancel all" and "Clear finished" in the dock.
- **Copy:** bordered (Line Strong, Action radius, `0 14px`) with an icon, the label and its `Ctrl+C` key hint. Once done it turns Done Green and reads "Copied".
- **Text link:** the default action. It is underlined at 50% of its own colour with a 3px offset, and the underline goes solid on hover. The quiet variant is Muted.
- **Icon buttons:** muted, 32–34px square, Field or Row radius, Raised or Surface fill on hover, always with an `aria-label`. The window's close button turns `#c42b1c` with white on hover, Windows's own, not a palette colour.

### Fields and choices
- **Field:** 34px tall on the Bench fill, Line border (Line Strong on hover), Field radius. Selects draw their own chevron.
- **Time fields:** 30px, `9ch` wide, centred, at weight 600, always drawn as a field so it is plain that a time can be typed.
- **Segmented:** a Bench track with a Line border (3px padding, Row radius). The checked segment is Raised with a Line Strong ring. A disabled segment is struck through in Faint.
- **Toggle:** a 34×20 track. Off is Line Strong with a Surface knob. On is Trim Yellow with a Bracket Ink knob, and the knob slides 14px in 140ms. A disabled toggle dims its switch, not its words.
- **Checkbox:** 16px, Thumb radius, a 1.5px Muted border on Bench. Ticked is Trim Yellow with an ink check.

### Clip list
- **Row:** a 60×40 thumbnail on the Well, the name at 550 and a Label line under it. The selected row has a Surface fill, a Line inset ring and a 3px Amber Mark bar outside its left edge. A done row's line is Done Green, and a left-out row's thumbnail drops to 40% opacity.
- **Row actions:** 28px icon buttons that show on hover, on focus and always on the selected row.
- **Rename:** a field laid over the name line, with an Amber Mark border.

### Stage
- **Well:** the near-black video frame (Action radius), the same in both schemes, so what sits on it has its own colours, in `app.css` beside `ring-well`: words and marks in `on-well` (white) or `on-well-muted` (the caption, the FFmpeg log, the unpressed side of the switch), on `well-glass` (`well-glass-hover` on hover) where they sit over a picture. Those overlays are the play/pause transport pill, the caption and the Original/Result switch, whose pressed side is `on-well` with `well` ink. The playhead is `on-well` too.
- **Plan row:** facts in a centred row, divided by Line hairlines. The verdict is a coloured 8px dot: green for good, Amber Mark for soft, Coral for rough.
- **File chip:** the finished file, on Surface with a Line Strong border and a grip at its end. Hover lifts it 1px and turns its border Done Green; it shows a grab cursor.

### Dock and size picker
- **Size figure:** the Headline number and its unit, with a pill tier badge. The whole figure is a button with a Raised hover.
- **Size picker:** a popover (Surface, Line Strong border, Popover radius, popover lift) holding two columns of tiles. The current tile is filled Trim Yellow.
- **Batch progress:** a 6px Raised bar with a Trim Yellow fill moved by `scaleX`, placed where Compress was and the same width.

### Sheets
Modal panels that slide in from the right (220ms, from 24px), over a fading Shade scrim. Each has a Title-type heading and a 32px close button. Tab stays inside, Escape closes, and focus returns to the opener.

### The trim bracket (signature)
- **Timeline:** a 68px filmstrip on the Well (Thumb radius). The parts that will be cut are washed with Bench at 78% and greyscaled. The kept range has 3px Trim Yellow bars top and bottom and 16px yellow handles outside it, with dark grip lines and a wider invisible grab area. While a handle is dragged, a yellow readout above it gives its time. Handles brighten on hover. Focus draws a 2px Ink ring. While compressing or done, the bracket fades to 45% yellow.
- **Encoding:** a dark veil over the not-yet-encoded part slides off by transform, led by a 2px yellow edge with a glow.
- **Empty state:** the same bracket, large (up to 720×300): 22px grips and 4px bars around a 5% yellow wash, with the Display line inside. It opens with a 700ms animation, its wash deepens on hover (9%), and it widens and deepens (14%) while files are held over it.

### Notices
Raised cards with a Line Strong border and a notice lift, rising 8px in 180ms, centred above the dock. The watch's pile question uses the same card under the title bar.

## Do's and Don'ts

### Do:
- **Do** keep one filled Trim Yellow button per state, and name every other action as a `.link` (exceptions: the file chip and Copy; see [src/CLAUDE.md](src/CLAUDE.md#interface-decisions)). As built, the dock's two Quiet buttons are a third exception.
- **Do** put Bracket Ink (`trim-ink`) on anything filled yellow, and give yellow controls the `trim-edge` inset outline.
- **Do** use `trim-mark` for thin yellow marks, so they read in light.
- **Do** move progress with `transform` (`scaleX`, `translateX`) and a 300ms linear transition.
- **Do** use the house easing `cubic-bezier(0.2, 0.8, 0.2, 1)` at 120–220ms for state changes, and let `prefers-reduced-motion` collapse every animation.
- **Do** write sentence case, plain verbs and commas between facts. Say what will happen, is happening or happened, and give an action one name everywhere.
- **Do** draw icons as 20px-grid line icons (1.6 stroke, round caps) from `Icon.svelte`, and label icon-only buttons with `aria-label`. As built, `Icon.svelte` also draws plus, down, sliders, folder, trash, check, play/pause and download/share, beyond the list in CLAUDE.md.
- **Do** check every change in both colour schemes.

### Don't:
- **Don't** use `trim` as decoration, as a heading colour or as a second accent.
- **Don't** put words in `faint`.
- **Don't** set interface text in Bricolage, or set Bricolage at full width.
- **Don't** give in-window surfaces drop shadows. Shadows are for popovers and notices.
- **Don't** add a second screen. Add a sheet, a stage state or a link.
- **Don't** animate `width` or `left` for progress.
- **Don't** use monospace for interface text. It is for the FFmpeg log (as built, the FFmpeg screen's install commands use it too).
