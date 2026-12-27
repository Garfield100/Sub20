<script lang="ts">
  import { app, backend } from "../app.svelte";
  import { plain, plural, readSize, sizeName, when, BIN, CODEC_LABEL } from "../format";
  import type { ClipFolder, EncoderStatus, Family, Profile, WatchStatus } from "../types";
  import Icon from "./Icon.svelte";
  import Segmented from "./Segmented.svelte";
  import Sheet from "./Sheet.svelte";
  import Toggle from "./Toggle.svelte";

  const s = $derived(app.settings!);
  let newSize = $state("");
  let sizeProblem = $state("");
  let testing = $state(false);
  let watch = $state.raw<WatchStatus | null>(null);

  // Keep the folder-watch status fresh while the panel is open.
  $effect(() => {
    const refresh = async () => (watch = await backend.watchStatus());
    void refresh();
    const timer = window.setInterval(refresh, 3000);
    return () => window.clearInterval(timer);
  });

  function describe(profile: Profile): string {
    const o = profile.options;
    const parts = [sizeName(o.targetMb), CODEC_LABEL[o.codec]];
    if (o.audioOnly) parts.push("sound only");
    else if (o.autoResolution) parts.push("auto resolution");
    else if (o.maxShortSide) parts.push(`${o.maxShortSide}p`);
    return parts.join(", ");
  }

  // Encoders grouped by what does the work, ones for other systems left out.
  const families = $derived.by(() => {
    const groups = new Map<Family, { label: string; encoders: EncoderStatus[] }>();
    for (const encoder of app.report?.encoders ?? []) {
      if (encoder.state === "elsewhere") continue;
      if (!groups.has(encoder.family)) groups.set(encoder.family, { label: encoder.familyLabel, encoders: [] });
      groups.get(encoder.family)!.encoders.push(encoder);
    }
    return [...groups.values()];
  });

  async function testAgain() {
    testing = true;
    await app.loadReport(true);
    testing = false;
  }

  // Recording apps' clip folders, offered unless one is already being watched.
  let clipFolders = $state.raw<ClipFolder[]>([]);
  void backend.clipFolders().then((found) => (clipFolders = found));
  const shortcuts = $derived(clipFolders.filter((found) => !(s.watch.enabled && s.watch.folder === found.path)));

  function watchClips(found: ClipFolder) {
    // New clips only: pointing the watch at a library shouldn't compress all of it.
    void app.saveSettings((n) => {
      n.watch.enabled = true;
      n.watch.folder = found.path;
      n.watch.recursive = found.recursive;
      n.watch.existing = "newOnly";
    });
  }

  async function pick(apply: (folder: string) => void) {
    const folder = await backend.pickFolder();
    if (folder) apply(folder);
  }

  // A save runs its change later, when the event no longer knows its field: every field below reads
  // its value first. One left empty or unreadable goes back to the saved number, and one out of
  // range shows the nearest allowed, which is what was stored.
  async function saveSeconds(field: HTMLInputElement, key: "stableSeconds" | "pollSeconds") {
    const seconds = Math.round(field.valueAsNumber); // NaN when empty.
    if (seconds > 0) await app.saveSettings((n) => (n.watch[key] = seconds));
    field.value = String(app.settings!.watch[key]); // Not `s`: the sheet may have closed.
  }

  const STATE_WORD = { works: "Works", failed: "Not working", missing: "Not in this FFmpeg", elsewhere: "" } as const;
</script>

<Sheet title="Settings" onclose={() => (app.sheet = null)}>
  <section>
    <h3>Sizes</h3>
    <p class="muted lede">The sizes offered when you click the number at the bottom of the window.</p>
    <div class="chips">
      {#each s.sizes as size (size)}
        <span class="chip">
          {sizeName(size)}
          <button type="button" aria-label="Remove {sizeName(size)}" disabled={s.sizes.length === 1}
            onclick={() => app.saveSettings((n) => (n.sizes = n.sizes.filter((x) => x !== size)))}>
            <Icon name="close" size={12} />
          </button>
        </span>
      {/each}
      <form onsubmit={(event) => {
        event.preventDefault();
        const read = readSize(newSize);
        if (read.problem !== undefined) {
          sizeProblem = read.problem;
          return;
        }
        // Lite puts its list right only as it opens, and the same size twice stops the list from drawing.
        void app.saveSettings((n) => {
          if (!n.sizes.includes(read.mb)) n.sizes.push(read.mb);
        });
        newSize = "";
      }}>
        <input class="field add" inputmode="decimal" placeholder="Add a size" aria-label="Add a size in MB" aria-invalid={!!sizeProblem}
          aria-describedby={sizeProblem ? "add-size-problem" : undefined} oninput={() => (sizeProblem = "")} bind:value={newSize} />
      </form>
    </div>
    {#if sizeProblem}<p id="add-size-problem" class="note bad" role="alert">{sizeProblem}</p>{/if}
  </section>

  <section>
    <h3>Profiles</h3>
    <p class="muted lede">Saved sets of options. The default one is loaded when the app opens. Save new ones from Options.</p>
    <div role="radiogroup" aria-label="Default profile">
      <ul class="list">
        {#each s.profiles as profile (profile.name)}
          <li>
            <label class="radio">
              <input type="radio" name="default-profile" checked={profile.name === s.defaultProfile}
                onchange={() => app.saveSettings((n) => (n.defaultProfile = profile.name))} />
              <span>
                <strong>{profile.name}</strong>
                <small class="muted">{describe(profile)}</small>
              </span>
            </label>
            <button type="button" class="icon" aria-label="Delete {profile.name}" title="Delete" disabled={s.profiles.length === 1}
              onclick={() => app.saveSettings((n) => (n.profiles = n.profiles.filter((p) => p.name !== profile.name)))}>
              <Icon name="trash" size={16} />
            </button>
          </li>
        {/each}
      </ul>
    </div>
  </section>

  {#if backend.can.files}
  <section>
    <h3>Where results go</h3>
    <Segmented
      label="Where results go"
      value={s.outputMode}
      options={[
        { value: "sameFolder", label: "Next to the original" },
        { value: "folder", label: "One folder" },
        { value: "replace", label: "Replace the original" },
      ]}
      onchange={(mode) => {
        if (mode === "folder" && !s.outputFolder) void pick((folder) => app.saveSettings((n) => { n.outputMode = "folder"; n.outputFolder = folder; }));
        else void app.saveSettings((n) => (n.outputMode = mode));
      }}
    />
    {#if s.outputMode === "folder"}
      <p class="path">
        <span title={s.outputFolder}>{s.outputFolder}</span>
        <button type="button" class="link" onclick={() => pick((folder) => app.saveSettings((n) => (n.outputFolder = folder)))}>Change</button>
      </p>
    {:else if s.outputMode === "replace"}
      <p class="muted note">The result takes the original's place, as clip.{app.options.container} or the name you gave it. The original goes to the {BIN}, so it can be put back. Watched folders still save beside the original.</p>
    {:else}
      <p class="muted note">A video called clip.mov is saved beside it as clip-{plain(app.options.targetMb)}mb.{app.options.container}. Originals are never changed.</p>
    {/if}
  </section>
  {/if}

  {#if backend.can.encoders}
  <section>
    <h3>Encoders</h3>
    <p class="muted lede">
      Each one was tested by encoding a few frames. The app uses the first working one for a format, graphics cards before the CPU. Switch one off to skip it.
    </p>
    {#if app.report}
      {#each families as family (family.label)}
        <h4>{family.label}</h4>
        <ul class="list tight">
          {#each family.encoders as encoder (encoder.name)}
            <li>
              <Toggle
                checked={encoder.state === "works" && !s.disabledEncoders.includes(encoder.name)}
                disabled={encoder.state !== "works"}
                onchange={(on) => app.saveSettings((n) => {
                  n.disabledEncoders = n.disabledEncoders.filter((name) => name !== encoder.name);
                  if (!on) n.disabledEncoders.push(encoder.name);
                })}
              >
                {CODEC_LABEL[encoder.codec]}{encoder.name === "libaom-av1" ? " (libaom, very slow)" : ""}
                <small class={encoder.state === "works" ? "works" : "muted"} title={encoder.detail ?? undefined}>
                  {STATE_WORD[encoder.state]}{encoder.detail ? `: ${encoder.detail}` : ""}
                </small>
              </Toggle>
            </li>
          {/each}
        </ul>
      {/each}
      <p class="note">
        <button type="button" class="link" onclick={testAgain} disabled={testing}>{testing ? "Testing…" : "Test again"}</button>
        <span class="muted">Last tested {when(app.report.checkedAt).toLowerCase()}.</span>
      </p>
    {:else if !app.ffmpeg || app.ffmpeg.found}
      <p class="muted">Testing encoders…</p>
    {:else}
      <p class="muted">FFmpeg has to be found before encoders can be tested.</p>
    {/if}
  </section>
  {/if}

  {#if backend.can.watch}
  <section>
    <h3>Folder watch</h3>
    <Toggle checked={s.watch.enabled} onchange={(on) => {
      if (on && !s.watch.folder) void pick((folder) => app.saveSettings((n) => { n.watch.enabled = true; n.watch.folder = folder; }));
      else void app.saveSettings((n) => (n.watch.enabled = on));
    }}>
      Watch a folder
      <small class="muted">{s.watch.compress ? "New videos are compressed straight away" : "New videos go on the bench, ready to trim"}, {backend.can.tray && s.watch.keepWatching ? "also from the tray when the window is closed." : "while the app is open."}</small>
    </Toggle>
    {#if shortcuts.length}
      <p class="note">
        {#each shortcuts as found (found.path)}
          <button type="button" class="link" title={found.path} onclick={() => watchClips(found)}>Watch {found.app} clips</button>
        {/each}
      </p>
    {/if}
    {#if s.watch.enabled}
      <div class="rows">
        <div class="row">
          <span class="label">Folder</span>
          <p class="path flush">
            <span title={s.watch.folder}>{s.watch.folder ?? "None chosen"}</span>
            <button type="button" class="link" onclick={() => pick((folder) => app.saveSettings((n) => (n.watch.folder = folder)))}>Change</button>
          </p>
        </div>
        <div class="row">
          <label for="watch-existing">Already there</label>
          <select id="watch-existing" class="field" value={s.watch.existing} onchange={(event) => {
            const existing = event.currentTarget.value as "newOnly" | "processExisting";
            void app.saveSettings((n) => (n.watch.existing = existing));
          }}>
            <option value="newOnly">Skip videos already in the folder</option>
            <option value="processExisting">{s.watch.compress ? "Compress those too" : "Put those on the bench too"}</option>
          </select>
        </div>
        <div class="row">
          <label for="watch-stable">Wait</label>
          <div class="pair">
            <div class="suffix">
              <input id="watch-stable" class="field" type="number" min="2" max="60" value={s.watch.stableSeconds}
                onchange={(event) => saveSeconds(event.currentTarget, "stableSeconds")} />
              <span>s unchanged</span>
            </div>
            <div class="suffix">
              <input class="field" type="number" min="2" max="300" aria-label="Seconds between checks" value={s.watch.pollSeconds}
                onchange={(event) => saveSeconds(event.currentTarget, "pollSeconds")} />
              <span>s between checks</span>
            </div>
          </div>
        </div>
      </div>
      <Toggle checked={s.watch.recursive} onchange={(on) => app.saveSettings((n) => (n.watch.recursive = on))}>
        Look inside subfolders too
      </Toggle>
      <Toggle checked={s.watch.compress} onchange={(on) => app.saveSettings((n) => (n.watch.compress = on))}>
        Compress new videos straight away
        <small class="muted">Without trimming, with the profile below.</small>
      </Toggle>
      {#if s.watch.compress}
        <div class="rows">
          <div class="row">
            <label for="watch-profile">Profile</label>
            <select id="watch-profile" class="field" value={s.watch.profile ?? ""} onchange={(event) => {
              const profile = event.currentTarget.value || null;
              void app.saveSettings((n) => (n.watch.profile = profile));
            }}>
              <option value="">The default profile</option>
              {#each s.profiles as profile (profile.name)}
                <option value={profile.name}>{profile.name}</option>
              {/each}
            </select>
          </div>
          <div class="row">
            <label for="watch-output">Results</label>
            <div>
              <select id="watch-output" class="field" value={s.watch.outputMode} onchange={(event) => {
                const mode = event.currentTarget.value as "sameFolder" | "folder";
                if (mode === "folder" && !s.watch.outputFolder) void pick((folder) => app.saveSettings((n) => { n.watch.outputMode = "folder"; n.watch.outputFolder = folder; }));
                else void app.saveSettings((n) => (n.watch.outputMode = mode));
              }}>
                <option value="sameFolder">Next to the original</option>
                <option value="folder">In another folder</option>
              </select>
              {#if s.watch.outputMode === "folder"}
                <p class="path">
                  <span title={s.watch.outputFolder}>{s.watch.outputFolder ?? "None chosen"}</span>
                  <button type="button" class="link" onclick={() => pick((folder) => app.saveSettings((n) => (n.watch.outputFolder = folder)))}>Change</button>
                </p>
              {/if}
            </div>
          </div>
          <div class="row">
            <label for="watch-originals">Originals</label>
            <select id="watch-originals" class="field" value={s.watch.originals} onchange={(event) => {
              const originals = event.currentTarget.value as "keep" | "delete" | "move";
              void app.saveSettings((n) => (n.watch.originals = originals));
            }}>
              <option value="keep">Leave them where they are</option>
              <option value="move">Move them into a "processed" folder</option>
              <option value="delete">Delete them once the result is saved</option>
            </select>
          </div>
        </div>
      {/if}
      {#if backend.can.tray}
        <Toggle checked={s.watch.keepWatching} onchange={(on) => app.saveSettings((n) => {
          n.watch.keepWatching = on;
          if (!on) n.watch.startAtSignIn = false;
        })}>
          Keep watching when the window is closed
          <small class="muted">Sub20 stays in the tray. Quit it from there.</small>
        </Toggle>
        {#if s.watch.keepWatching}
          <Toggle checked={s.watch.startAtSignIn} onchange={(on) => app.saveSettings((n) => (n.watch.startAtSignIn = on))}>
            Start in the tray when I sign in
            <small class="muted">Sub20 starts watching with no window when you sign in to Windows.</small>
          </Toggle>
        {/if}
      {/if}
      <!-- On the bench, notices come only from the tray (plan 7's 7.6). -->
      {#if s.watch.compress || (backend.can.tray && s.watch.keepWatching)}
        <Toggle checked={s.watch.notify} onchange={(on) => app.saveSettings((n) => (n.watch.notify = on))}>
          {s.watch.compress ? "Tell me when a watched clip is ready, never during a game" : "Tell me when a clip goes on the bench with the window closed, never during a game"}
        </Toggle>
      {/if}
      {#if watch}
        <p class="note" class:bad={!!watch.problem}>
          {#if watch.problem}
            {watch.problem}
          {:else if watch.paused}
            Paused until you resume it in History or Sub20 starts again.
          {:else if watch.running && !s.watch.compress}
            Watching. {watch.benched} put on the bench since the app opened.
          {:else if watch.running}
            Watching. {watch.done} compressed{watch.failed ? `, ${watch.failed} failed` : ""}{watch.inProgress ? `, ${watch.inProgress} in progress` : ""} since the app opened.
            {#if watch.waiting}{plural(watch.waiting, "clip is", "clips are")} waiting: close Settings to compress or skip {watch.waiting === 1 ? "it" : "them"}.{/if}
          {:else}
            Not watching.
          {/if}
        </p>
      {/if}
    {/if}
  </section>
  {/if}

  {#if backend.can.ffmpeg}
  <section>
    <h3>Working</h3>
    <div class="rows">
      <div class="row wide">
        <label for="set-parallel">Videos at once</label>
        <select id="set-parallel" class="field" value={s.parallelJobs} onchange={(event) => {
          const count = Number(event.currentTarget.value);
          void app.saveSettings((n) => (n.parallelJobs = count));
        }}>
          <option value={0}>Decide for me</option>
          {#each [1, 2, 3, 4, 6, 8] as count (count)}
            <option value={count}>{count}</option>
          {/each}
        </select>
      </div>
      <div class="row wide">
        <label for="set-keep">Keep history</label>
        <select id="set-keep" class="field" value={s.historyEnabled ? s.historyKeepDays : -1} onchange={(event) => {
          const days = Number(event.currentTarget.value);
          void app.saveSettings((n) => { n.historyEnabled = days >= 0; if (days >= 0) n.historyKeepDays = days; });
        }}>
          <option value={0}>Forever</option>
          <option value={7}>For a week</option>
          <option value={30}>For 30 days</option>
          <option value={90}>For 90 days</option>
          <option value={-1}>Never</option>
        </select>
      </div>
    </div>
  </section>
  {/if}

  {#if backend.can.ffmpeg}
  <section>
    <h3>FFmpeg</h3>
    {#if !app.ffmpeg}
      <p class="muted">Checking FFmpeg…</p>
    {:else if app.ffmpeg.found}
      <p class="path flush">
        <span title={app.ffmpeg.folder}>{app.ffmpeg.version ?? "Found"} in {app.ffmpeg.folder}</span>
      </p>
    {:else if app.ffmpeg.problem}
      <p class="bad">Found in {app.ffmpeg.folder}, but {app.ffmpeg.problem}.</p>
    {:else}
      <p class="bad">Not found. Install FFmpeg, or choose the folder that holds ffmpeg and ffprobe.</p>
    {/if}
    <p class="note">
      <button type="button" class="link" onclick={() => pick((folder) => app.saveSettings((n) => (n.ffmpegFolder = folder)))}>Use FFmpeg from another folder</button>
      {#if s.ffmpegFolder}
        <button type="button" class="link quiet" onclick={() => app.saveSettings((n) => (n.ffmpegFolder = null))}>Find it automatically</button>
      {/if}
    </p>
  </section>
  {/if}

  {#if backend.can.updates}
  <section>
    <h3>Updates</h3>
    <Toggle checked={s.checkUpdates} onchange={(on) => app.saveSettings((n) => (n.checkUpdates = on))}>
      Check for updates when Sub20 opens
    </Toggle>
    <p class="note">
      {#if app.updating}
        Downloading Sub20 {app.update?.version}. The app restarts when it's installed.
      {:else if app.update}
        Sub20 {app.update.version} is out.
        <button type="button" class="link" onclick={() => app.installUpdate()}>
          {app.busy.length ? "Stop compressing, update and restart" : "Update and restart"}
        </button>
      {:else}
        Asks GitHub for the latest version number. Nothing about you or your files is sent.
        <button type="button" class="link quiet" onclick={() => app.checkUpdate()}>Check now</button>
      {/if}
    </p>
  </section>
  {/if}

  <p class="about muted">
    <button type="button" class="link quiet" onclick={() => (app.sheet = "keys")}>Keyboard shortcuts (?)</button><br />
    Sub20{backend.can.ffmpeg ? "" : " Lite"} {app.version}{app.bundled ? ", FFmpeg included" : ""}, free and open source under the MIT licence.
    Not affiliated with Discord.<br />
    {#if app.ffmpegNotice}
      FFmpeg is free software under the GNU GPL.
      <button type="button" class="link quiet" onclick={() => app.ffmpegNotice && backend.openFile(app.ffmpegNotice)}>Its licence and source</button><br />
    {/if}
    <button type="button" class="link quiet" onclick={() => app.copyDiagnostics()}>Copy diagnostics</button>
    for a bug report. Sub20 sends nothing about you anywhere{backend.can.ffmpeg ? "" : ", and your videos never leave this device"}.
  </p>
</Sheet>

<style>
  section {
    padding: 20px 0 22px;
    border-top: 1px solid var(--line);
  }

  section:first-child {
    border-top: 0;
    padding-top: 6px;
  }

  h3 {
    margin-bottom: 10px;
    font-family: var(--display);
    font-stretch: 88%;
    font-size: var(--step-2);
    font-weight: 600;
  }

  h4 {
    margin: 14px 0 2px;
    color: var(--muted);
    font-weight: 500;
  }

  .lede {
    margin: -4px 0 12px;
    font-size: var(--step--1);
    max-width: 44em;
  }

  .note {
    margin-top: 10px;
    font-size: var(--step--1);
    display: flex;
    flex-wrap: wrap;
    gap: 4px 14px;
  }

  .bad {
    color: var(--bad);
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .chip {
    display: flex;
    align-items: center;
    gap: 4px;
    height: 32px;
    padding: 0 6px 0 12px;
    border: 1px solid var(--line);
    border-radius: 16px;
    font-weight: 600;
  }

  .chip button {
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    border-radius: 50%;
    color: var(--muted);
  }

  .chip button:hover:not(:disabled) {
    background: var(--raised);
    color: var(--text);
  }

  .chip button:disabled {
    visibility: hidden;
  }

  .add {
    width: 104px;
    height: 32px;
    border-radius: 16px;
    padding: 0 12px;
  }

  .list {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .list li {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 0;
  }

  .list.tight li {
    padding: 2px 0;
    display: block;
  }

  .radio {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 12px;
    cursor: pointer;
  }

  .radio input {
    width: 16px;
    height: 16px;
    margin: 0;
    accent-color: var(--trim);
  }

  .radio span {
    display: grid;
  }

  small {
    display: block;
    font-size: var(--step--1);
    overflow: hidden;
    text-overflow: ellipsis;
  }

  small.works {
    color: var(--ok);
  }

  .list.tight small {
    max-width: 300px;
    white-space: nowrap;
  }

  .icon {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border-radius: 6px;
    color: var(--muted);
  }

  .icon:hover:not(:disabled) {
    background: var(--raised);
    color: var(--text);
  }

  .icon:disabled {
    visibility: hidden;
  }

  .path {
    display: flex;
    align-items: baseline;
    gap: 12px;
    margin-top: 10px;
  }

  .path.flush {
    margin-top: 0;
    padding-top: 7px;
  }

  .path span {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    direction: rtl;
    text-align: left;
    user-select: text;
    -webkit-user-select: text;
  }

  .rows {
    display: grid;
    gap: 12px;
    margin: 14px 0;
  }

  .row {
    display: grid;
    grid-template-columns: 96px minmax(0, 1fr);
    gap: 12px;
    align-items: start;
  }

  .row.wide {
    grid-template-columns: 140px minmax(0, 1fr);
  }

  .row > label,
  .row > .label {
    padding-top: 8px;
    color: var(--muted);
  }

  .pair {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }

  .suffix {
    position: relative;
  }

  .suffix input {
    padding-right: 4px;
  }

  .suffix span {
    position: absolute;
    right: 10px;
    top: 50%;
    transform: translateY(-50%);
    color: var(--muted);
    font-size: var(--step--1);
    pointer-events: none;
  }

  .about {
    padding-top: 18px;
    border-top: 1px solid var(--line);
    font-size: var(--step--1);
  }
</style>
