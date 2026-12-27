<script lang="ts">
  // The bottom bar: one size, one sentence of options, one action.
  import { app } from "../app.svelte";
  import { discordTier, plain, readSize, sizeName, sizeParts, plural, CODEC_LABEL } from "../format";
  import { cqAttempt } from "../cq";
  import Icon from "./Icon.svelte";

  let picking = $state(false);
  let custom = $state("");
  let problem = $state("");
  let picker = $state<HTMLElement | null>(null);
  let figure = $state<HTMLButtonElement | null>(null);
  let sizeField = $state<HTMLInputElement | null>(null);

  // Opening the picker puts the cursor in "Another size", by mouse or key.
  $effect(() => {
    if (picking) sizeField?.focus();
  });

  // Escape from anywhere in the picker closes it and puts focus back on the
  // size, and tabbing out of it closes it too.
  function pickerKeys(event: KeyboardEvent) {
    if (event.key !== "Escape") return;
    event.stopPropagation();
    picking = false;
    figure?.focus();
  }

  // "20 MB, Free": what a screen reader says for a size.
  const spoken = (mb: number) => [sizeName(mb), discordTier(mb)].filter(Boolean).join(", ");

  function leftPicker(event: FocusEvent) {
    if (picker && !picker.contains(event.relatedTarget as Node | null) && event.relatedTarget) picking = false;
  }

  const mac = navigator.platform.toLowerCase().includes("mac");
  const shortcut = mac ? "⌘ Return" : "Ctrl+Enter";
  const sizes = $derived(app.settings?.sizes ?? []);
  const pending = $derived(app.pending.length);
  const leftOut = $derived(app.leftOut.length);
  const busy = $derived(app.busy.length);
  const finished = $derived(app.finished.length);

  // The whole batch as one number: finished clips count in full, running
  // ones by their own percent, waiting ones as nothing yet.
  const overall = $derived.by(() => {
    const total = finished + busy;
    if (total === 0) return 0;
    const running = app.busy.reduce((sum, clip) => sum + (clip.status === "running" ? clip.percent : 0), 0);
    return Math.min(100, (finished * 100 + running) / total);
  });

  function setSize(mb: number) {
    app.options.targetMb = mb;
    app.options.videoKbps = null;
    picking = false;
    custom = "";
    problem = "";
    // The button or field chosen with goes with the picker, so focus goes back to the size.
    figure?.focus();
  }

  // What the options amount to, as a sentence.
  const summary = $derived.by(() => {
    const o = app.options;
    const cq = cqAttempt(o, app.report, new Set(app.settings?.disabledEncoders ?? []));
    if (o.audioOnly) return `Sound only, ${o.audio === "opus" ? "Opus" : "AAC"} at ${o.audioKbps} kbps`;
    const caveat = { h264: "", hevc: " (may not play on every device)", av1: " (may not play on phones)" }[o.codec];
    const parts = [CODEC_LABEL[o.codec] + caveat];
    if (o.autoResolution) parts.push("resolution picked for you");
    else if (o.maxShortSide) parts.push(`up to ${o.maxShortSide}p`);
    else if (o.maxWidth || o.maxHeight) parts.push("custom size limit");
    else parts.push("original resolution");
    if (o.maxFps) parts.push(`${plain(o.maxFps)} fps at most`);
    if (o.audio === "none") parts.push("no sound");
    if (o.effort === "max") parts.push("best quality");
    if (cq !== null) parts.push(`quality ${cq} first`);
    return parts.join(", ");
  });

  $effect(() => {
    if (!picking) return;
    const close = (event: PointerEvent) => {
      if (picker && !picker.contains(event.target as Node)) picking = false;
    };
    window.addEventListener("pointerdown", close, true);
    return () => window.removeEventListener("pointerdown", close, true);
  });
</script>

<footer>
  <div class="size" bind:this={picker} onfocusout={leftPicker}>
    <span class="lead">{app.options.videoKbps ? "Encode at" : app.clips.length === 1 ? "Fit it in" : "Fit each video in"}</span>
    <button
      type="button"
      class="figure"
      bind:this={figure}
      aria-haspopup="dialog"
      aria-expanded={picking}
      onclick={() => (picking = !picking)}
      title="Change the size limit"
    >
      <!-- Named by what it shows (label in name); the spaces part the words for a screen reader, the flex gap on screen. -->
      {#if app.options.videoKbps}
        <b>{plain(app.options.videoKbps, 0)}</b> <span>kbps</span>
      {:else}
        <b>{sizeParts(app.options.targetMb).value}</b> <span>{sizeParts(app.options.targetMb).unit}</span>
        {#if discordTier(app.options.targetMb)}<small class="tier">{discordTier(app.options.targetMb)}</small>{/if}
      {/if}
      <i class="unseen">, size limit</i>
      <Icon name="down" size={16} />
    </button>

    {#if picking}
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
      <div class="picker" role="dialog" aria-label="Size limit" tabindex="-1" onkeydown={pickerKeys}>
        <div class="choices">
          {#each sizes as size (size)}
            <button type="button" class:current={!app.options.videoKbps && size === app.options.targetMb} aria-pressed={!app.options.videoKbps && size === app.options.targetMb} aria-label={spoken(size)} onclick={() => setSize(size)}>
              <b>{sizeParts(size).value}<span>{sizeParts(size).unit}</span></b>
              {#if discordTier(size)}<small>{discordTier(size)}</small>{/if}
            </button>
          {/each}
        </div>
        <form
          onsubmit={(event) => {
            event.preventDefault();
            const read = readSize(custom);
            if (read.problem === undefined) setSize(read.mb);
            else problem = read.problem;
          }}
        >
          <input
            bind:this={sizeField}
            class="field"
            inputmode="decimal"
            placeholder="Another size"
            aria-label="Another size in MB"
            aria-invalid={!!problem}
            aria-describedby={problem ? "size-problem" : undefined}
            oninput={() => (problem = "")}
            bind:value={custom}
          />
          {#if !/[a-z]/i.test(custom)}<span class="unit">MB</span>{/if}
        </form>
        {#if problem}<p id="size-problem" class="bad" role="alert">{problem}</p>{/if}
        <p class="muted">Every result is checked. If one comes out over the limit, it is compressed again until it fits.</p>
      </div>
    {/if}
  </div>

  <button type="button" class="options" onclick={() => (app.sheet = "options")} title="Change format, resolution, sound and more">
    <Icon name="sliders" />
    <span>{summary}</span>
  </button>

  <div class="actions">
    {#if busy > 0}
      <div class="batch" role="progressbar" aria-label="All videos" aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.floor(overall)}>
        <!-- The count only: a percentage here disagreed with the clip's own (it is the batch's), so the bar carries it. -->
        <span class="words">
          <span class="muted">{finished} of {finished + busy} done</span>
        </span>
        <span class="bar"><span style:transform="scaleX({overall / 100})"></span></span>
      </div>
      <button type="button" class="quiet" onclick={() => app.cancelAll()}>Cancel all</button>
    {:else if pending > 0}
      <button type="button" class="primary" onclick={() => app.compress()} aria-keyshortcuts={mac ? "Meta+Enter" : "Control+Enter"}>
        {#if leftOut > 0}
          Compress {pending} of {plural(pending + leftOut, "video")}
        {:else}
          Compress {pending === 1 && app.clips.length === 1 ? "" : plural(pending, "video")}
        {/if}
        <kbd aria-hidden="true">{shortcut}</kbd>
      </button>
    {:else if finished > 0}
      <button type="button" class="quiet" onclick={() => app.clearFinished()}>Clear finished</button>
    {:else if leftOut > 0}
      <span class="muted">{plural(leftOut, "video")} left out</span>
    {/if}
  </div>
</footer>

<style>
  footer {
    grid-column: 1 / -1;
    display: grid;
    grid-template-columns: auto 1fr auto;
    align-items: center;
    gap: 28px;
    padding: 12px 24px 14px;
    border-top: 1px solid var(--line);
    background: var(--surface);
  }

  .size {
    position: relative;
    display: flex;
    align-items: baseline;
    gap: 12px;
  }

  .lead {
    color: var(--muted);
  }

  /* The one loud piece of type: the number everything else answers to. */
  .unseen {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  .figure {
    position: relative;
    display: flex;
    align-items: baseline;
    gap: 6px;
    padding: 0 8px 0 10px;
    margin: -4px 0;
    border-radius: 8px;
    font-family: var(--display);
    line-height: 1.1;
  }

  .figure:hover,
  .figure[aria-expanded="true"] {
    background: var(--raised);
  }

  .figure b {
    font-size: var(--step-4);
    font-weight: 750;
    font-stretch: 78%;
    letter-spacing: -0.02em;
  }

  .figure span {
    font-size: var(--step-2);
    font-weight: 600;
    font-stretch: 85%;
    color: var(--muted);
  }

  .figure .tier {
    align-self: center;
    margin-left: 4px;
    padding: 2px 7px;
    border: 1px solid var(--line-strong);
    border-radius: 999px;
    color: var(--muted);
    font-family: var(--body);
    font-size: var(--step--1);
    font-weight: 600;
  }

  .figure :global(svg) {
    align-self: center;
    margin-left: 2px;
    color: var(--muted);
  }

  .picker {
    position: absolute;
    left: 0;
    bottom: calc(100% + 14px);
    width: 320px;
    padding: 14px;
    display: grid;
    gap: 12px;
    border: 1px solid var(--line-strong);
    border-radius: 12px;
    background: var(--surface);
    box-shadow: 0 18px 50px -12px rgb(0 0 0 / 0.55);
    animation: rise 160ms var(--ease);
    z-index: 10;
  }

  /* Tiles: the size, and under it the Discord limit it matches. */
  .choices {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 6px;
  }

  .choices button {
    display: grid;
    gap: 1px;
    min-height: 52px;
    padding: 8px 12px;
    border: 1px solid var(--line);
    border-radius: 10px;
    text-align: left;
  }

  .choices b {
    font-family: var(--display);
    font-size: var(--step-2);
    font-weight: 700;
    font-stretch: 85%;
  }

  .choices b span {
    margin-left: 3px;
    color: var(--muted);
    font-family: var(--body);
    font-size: var(--step--1);
    font-weight: 500;
  }

  .choices small {
    color: var(--muted);
    font-size: var(--step--1);
  }

  .choices button.current small {
    color: inherit;
    opacity: 0.75;
  }

  .choices button:hover {
    border-color: var(--line-strong);
    background: var(--raised);
  }

  .choices button.current {
    border-color: var(--trim);
    background: var(--trim);
    box-shadow: inset 0 0 0 1px var(--trim-edge);
    color: var(--trim-ink);
  }

  .choices button.current span {
    color: inherit;
    opacity: 0.7;
  }

  form {
    position: relative;
  }

  .unit {
    position: absolute;
    right: 12px;
    top: 50%;
    transform: translateY(-50%);
    color: var(--muted);
    pointer-events: none;
  }

  .picker p {
    font-size: var(--step--1);
  }

  .bad {
    color: var(--bad);
  }

  .options {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
    justify-self: start;
    max-width: 100%;
    height: 36px;
    padding: 0 12px 0 10px;
    border-radius: 8px;
    color: var(--muted);
    text-align: left;
  }

  .options span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .options:hover {
    background: var(--raised);
    color: var(--text);
  }

  .actions {
    display: flex;
    align-items: center;
    gap: 16px;
    min-height: 44px;
  }

  /* Batch progress: sits where the Compress button was, the same width. */
  .batch {
    display: grid;
    gap: 6px;
    width: 220px;
  }

  .batch .words {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
  }

  .bar {
    height: 6px;
    overflow: hidden;
    border-radius: 999px; /* Bar: half the thickness */
    background: var(--raised);
  }

  /* Scaled, not resized: progress costs no layout. The bar's own rounded
     ends clip it. */
  .bar span {
    display: block;
    height: 100%;
    background: var(--trim);
    box-shadow: inset 0 0 0 1px var(--trim-edge);
    transform-origin: left;
    transition: transform 300ms linear;
  }

  .primary,
  .quiet {
    height: 44px;
    padding: 0 22px;
    border-radius: 10px;
    font-size: var(--step-1);
    font-weight: 650;
    white-space: nowrap;
  }

  .primary {
    background: var(--trim);
    box-shadow: inset 0 0 0 1px var(--trim-edge);
    color: var(--trim-ink);
    transition: transform 120ms var(--ease), filter 120ms;
  }

  /* The shortcut, as Copy shows Ctrl+C: in the button's own ink. */
  .primary kbd {
    margin-left: 10px;
    padding: 1px 6px;
    border: 1px solid color-mix(in srgb, currentColor 40%, transparent);
    border-radius: 5px;
    font: inherit;
    font-size: var(--step--1);
    font-weight: 550;
  }

  /* No keyboard to press it with. */
  @media (max-width: 720px), (pointer: coarse) {
    .primary kbd {
      display: none;
    }
  }

  .primary:hover {
    filter: brightness(1.07);
  }

  .primary:active {
    transform: scale(0.98);
  }

  .quiet {
    border: 1px solid var(--line-strong);
  }

  .quiet:hover {
    background: var(--raised);
  }

  @keyframes rise {
    from {
      transform: translateY(6px);
      opacity: 0;
    }
  }

  /* Narrow: the size and the options share a row, the action takes the next. */
  @media (max-width: 720px) {
    footer {
      grid-template-columns: auto minmax(0, 1fr);
      gap: 10px 12px;
      padding: 10px 16px calc(12px + env(safe-area-inset-bottom));
    }

    .lead {
      display: none;
    }

    .options {
      justify-self: end;
    }

    .actions {
      grid-column: 1 / -1;
      justify-content: stretch;
    }

    .actions > * {
      flex: 1;
    }

    .primary,
    .quiet {
      justify-content: center;
    }

    .picker {
      width: min(320px, calc(100vw - 32px));
    }
  }
</style>
