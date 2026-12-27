// The window's state: the clips on the bench, what is selected, the options
// in force, and the bridge to the backend.

import { mockBackend } from "./mock";
import { tauriBackend } from "./tauri";
import { webBackend } from "./web/backend";
import { baseName, plain } from "./format";
import { DEFAULT_CQ, normalizeCq } from "./cq";
import { snapStart } from "./keyframes";
import type {
  Added, Backend, BenchClip, EncodeOptions, FfmpegOffer, FfmpegStatus, Fetching, JobEvent, JobResult, MediaInfo, Phase, Plan, Report, Settings, Trim,
  NoticeClick, ShellWatchedJob, UpdateInfo, WatchStatus,
} from "./types";

/** Sub20 Lite: the web build, or `?lite` under `npm run dev`. Both are
 *  decided when the bundle is built, so the desktop build leaves Lite out. */
const LITE = import.meta.env.VITE_TARGET === "web" || (import.meta.env.DEV && new URLSearchParams(location.search).has("lite"));

export const backend: Backend = LITE ? webBackend : "__TAURI_INTERNALS__" in window ? tauriBackend : mockBackend;

export type ClipStatus = "ready" | "queued" | "running" | "done" | "failed" | "canceled";

/** Shortest piece a trim may keep, in seconds. */
export const MIN_KEEP = 0.5;

const LOG_LINES = 400;

/** Files read side by side when videos are added. */
const ADD_AT_ONCE = 6;
/** Filmstrips made side by side; each runs up to four FFmpeg processes. */
const THUMBS_AT_ONCE = 2;

export class Clip {
  readonly key = crypto.randomUUID();
  readonly path: string;
  readonly name: string;
  readonly info: MediaInfo;

  start = $state(0);
  end = $state(0);
  thumbs = $state.raw<string[]>([]);
  /** What to call the result, as typed in the clip list; null uses the default. */
  outputName = $state<string | null>(null);
  status = $state<ClipStatus>("ready");
  jobId = $state<string | null>(null);
  phase = $state<Phase | null>(null);
  percent = $state(0);
  eta = $state<number | null>(null);
  encoder = $state<string | null>(null);
  retries = $state(0);
  fallback = $state<{ from: string; to: string } | null>(null);
  result = $state<JobResult | null>(null);
  /** Just copied to the clipboard; the Copy button says so for a moment. */
  copied = $state(false);
  error = $state<string | null>(null);
  log = $state.raw<string[]>([]);
  plan = $state.raw<Plan | null>(null);
  planError = $state<string | null>(null);
  /** Kept on the bench but skipped by "Compress". */
  leftOut = $state(false);
  /** The part of a finished result to keep, in seconds into the result. */
  cutStart = $state(0);
  cutEnd = $state(0);
  /** The result's own filmstrip and keyframes, loaded when it is first shown;
   *  null keyframes means not known yet, so it can't be cut. */
  resultThumbs = $state.raw<string[]>([]);
  keyframes = $state.raw<number[] | null>(null);
  /** The result file those were loaded for. */
  resultTrack: string | null = null;
  /** A cut is being made. */
  cutting = $state(false);

  constructor(path: string, name: string, info: MediaInfo) {
    this.path = path;
    this.name = name;
    this.info = info;
    this.end = info.duration;
  }

  get duration(): number {
    return this.info.duration;
  }

  get trimmed(): boolean {
    return this.start > 0.02 || this.duration - this.end > 0.02;
  }

  get trim(): Trim | null {
    return this.trimmed ? { start: this.start, end: this.end } : null;
  }

  get kept(): number {
    return this.end - this.start;
  }

  /** Queued or encoding: the trim is locked. */
  get busy(): boolean {
    return this.status === "queued" || this.status === "running";
  }

  /** Could go in the next "Compress": not running, not finished, and it fits. */
  get compressible(): boolean {
    return (this.status === "ready" || this.status === "failed" || this.status === "canceled") && !this.planError;
  }

  /** Will be included the next time "Compress" is pressed. */
  get pending(): boolean {
    return this.compressible && !this.leftOut;
  }

  /** The handles on the result have been moved in from its ends. */
  get cutPending(): boolean {
    return !!this.result && (this.cutStart > 0.02 || this.result.duration - this.cutEnd > 0.02);
  }

  /** Shows a finished result, all of it kept. */
  finish(result: JobResult) {
    this.status = "done";
    this.percent = 100;
    this.result = result;
    this.cutStart = 0;
    this.cutEnd = result.duration;
    this.resultThumbs = [];
    this.keyframes = null;
    this.resultTrack = null;
  }
}

/** Tells the backend a clip's result is no longer shown, so Lite can let its file go. */
function forget(clip: Clip) {
  if (clip.result) void backend.forget(clip.result.output).catch(() => {});
}

export type Sheet = "options" | "settings" | "history" | "keys" | null;

/** A clip the folder watch is compressing or has compressed, this session. */
export interface WatchedJob extends ShellWatchedJob {
  name: string;
  /** Just copied; the row's Copy says so for a moment. */
  copied: boolean;
}

/** A watch job as History shows it. */
function watchedJob(job: ShellWatchedJob): WatchedJob {
  return { ...job, name: job.input.split(/[\\/]/).pop() ?? job.input, copied: false };
}

/** How often the watch's state is asked for while one is on. */
const WATCH_POLL_MS = 4000;

const FALLBACK_OPTIONS: EncodeOptions = {
  targetMb: 10, videoKbps: null, cq: null, cqValue: DEFAULT_CQ, codec: "h264", encoder: null, audio: "opus", audioKbps: 128, effort: "p4",
  tune: "hq", container: "mp4", autoResolution: true, minAutoHeight: 240, maxShortSide: null, maxWidth: null,
  maxHeight: null, maxFps: null, audioOnly: false, fastFinalize: false, hardwareDecode: false, mixAudio: true,
};

/** Fill fields added after a profile was saved and normalize the CQ pair. */
function normalizeOptions(options: EncodeOptions): EncodeOptions {
  const normalized = { ...FALLBACK_OPTIONS, ...structuredClone($state.snapshot(options)) };
  normalizeCq(normalized);
  return normalized;
}

class App {
  ready = $state(false);
  version = $state("");
  /** FFmpeg ships inside this build. */
  bundled = $state(false);
  ffmpegNotice = $state<string | null>(null);
  /** The FFmpeg this system can download, for the lean build without one. */
  ffmpegOffer = $state<FfmpegOffer | null>(null);
  /** How the FFmpeg download is going, while it runs. */
  fetching = $state<Fetching | null>(null);
  /** Why the last FFmpeg download failed. */
  fetchError = $state<string | null>(null);
  clips = $state<Clip[]>([]);
  selectedKey = $state<string | null>(null);
  options = $state<EncodeOptions>({ ...FALLBACK_OPTIONS });
  /** The profile the options were last loaded from. */
  profile = $state<string | null>(null);
  settings = $state<Settings | null>(null);
  /** Null until FFmpeg has answered, which can take it ten seconds. */
  ffmpeg = $state<FfmpegStatus | null>(null);
  report = $state.raw<Report | null>(null);
  sheet = $state<Sheet>(null);
  /** Files are being dragged over the window. */
  dragging = $state(false);
  /** The clip whose output name is being edited in the list. */
  renaming = $state<Clip | null>(null);
  /** Dropped or opened files are being read. */
  get adding(): boolean {
    return this.#adding > 0;
  }
  /** How many `add` calls are reading files; drops and opened videos can overlap. */
  #adding = $state(0);
  notices = $state<{ id: number; text: string }[]>([]);
  /** The folder watch's state, while one is set up. */
  watch = $state.raw<WatchStatus | null>(null);
  /** What the watch did this session, newest first. */
  watched = $state<WatchedJob[]>([]);
  /** Watched clips that finished since History was last opened. */
  unseen = $state(0);
  /** A newer release, found at startup when the settings allow it. */
  update = $state<UpdateInfo | null>(null);
  /** The update is downloading and about to restart the app. */
  updating = $state(false);

  #byJob = new Map<string, Clip>();
  #early: JobEvent[] = [];
  #planTimers = new Map<string, number>();
  #noticeId = 0;
  #saving: Promise<void> = Promise.resolve();

  get selected(): Clip | null {
    return this.clips.find((clip) => clip.key === this.selectedKey) ?? this.clips[0] ?? null;
  }

  get pending(): Clip[] {
    return this.clips.filter((clip) => clip.pending);
  }

  /** Clips that could be compressed but were left out. */
  get leftOut(): Clip[] {
    return this.clips.filter((clip) => clip.compressible && clip.leftOut);
  }

  /** Clips that could go in the next Compress, ticked or not. */
  get compressible(): Clip[] {
    return this.clips.filter((clip) => clip.compressible);
  }

  /** The clip list shows checkboxes: more than one video, and one to choose. */
  get choosing(): boolean {
    return this.clips.length > 1 && this.clips.some((clip) => clip.compressible);
  }

  get busy(): Clip[] {
    return this.clips.filter((clip) => clip.busy);
  }

  get finished(): Clip[] {
    return this.clips.filter((clip) => clip.status === "done");
  }

  async init() {
    // Listening before the shell counts the window as ready, so a clip the
    // watch benches in between isn't missed; they wait until the saved
    // bench is back.
    const early: string[][] = [];
    let benched = (paths: string[]) => {
      early.push(paths);
      this.#keep(paths);
    };
    await backend.onBenched((paths) => benched(paths));
    await backend.onOpened((paths) => void this.add(paths));
    await backend.onDrop((event) => {
      if (event.type === "drop") {
        this.dragging = false;
        void this.add(event.paths);
      } else {
        this.dragging = event.type === "over";
      }
    });
    const boot = await backend.bootstrap();
    this.#benchUnread = [...boot.bench, ...this.#benchUnread.filter((kept) => !boot.bench.some((clip) => clip.path === kept.path))];
    this.#keep(boot.openedWith);
    this.settings = boot.settings;
    this.version = boot.version;
    this.bundled = boot.bundled;
    this.ffmpegNotice = boot.ffmpegNotice;
    this.ffmpegOffer = boot.ffmpegOffer;
    // A window built again after closing lists what the watch did meanwhile.
    this.watched = boot.watched.map(watchedJob);
    this.loadProfile(boot.settings.defaultProfile);
    if (boot.settings.lastOptions) this.#restore(boot.settings.lastOptions);
    this.#rememberOptions();
    await backend.onJob((event) => this.#onJob(event));
    await backend.onNotice((notice) => void this.openNotice(notice));
    this.ready = true;
    // Asked with the window up: it was blank until FFmpeg answered.
    void this.checkFfmpeg();
    // The bench as it was left comes back first, then what Sub20 was opened
    // with, without taking the selection from a video opened meanwhile.
    const restored = this.add(boot.bench.map((clip) => clip.path), { select: false });
    this.#keepBench();
    void restored.finally(() => {
      if (boot.openedWith.length) void this.add(boot.openedWith);
      // Clips the watch puts on the bench join without taking the selection.
      benched = (paths) => void this.add(paths, { select: false });
      early.forEach(benched);
      // A notice clicked while there was no window, once the clip it names
      // is back on the bench.
      if (boot.notice) void this.openNotice(boot.notice);
    });
    if (boot.settings.checkUpdates) void this.checkUpdate(true);
    void this.#followWatch();
  }

  /** A watch is set up and running. */
  get watching(): boolean {
    return !!this.settings?.watch.enabled && !!this.watch?.running;
  }

  /** Asks for the watch's state now and then while one is set up. */
  async #followWatch() {
    for (;;) {
      if (this.settings?.watch.enabled) await this.refreshWatch();
      else this.watch = null;
      await new Promise((resolve) => window.setTimeout(resolve, WATCH_POLL_MS));
    }
  }

  async refreshWatch() {
    try {
      this.watch = await backend.watchStatus();
    } catch {
      // The next poll tries again.
    }
  }

  /** Compress the clips held for the question, or skip them. */
  async decidePile(compress: boolean) {
    try {
      this.watch = await backend.watchDecide(compress);
    } catch (error) {
      this.notify(String(error));
    }
  }

  /** Pauses the watch until resumed or Sub20 starts again, or resumes it. */
  async pauseWatch(paused: boolean) {
    try {
      this.watch = await backend.watchPause(paused);
    } catch (error) {
      this.notify(String(error));
    }
  }

  /** Puts a watched clip on the bench, finished, so the stage can preview,
   *  copy, rename and trim it like any other. */
  async openWatched(job: WatchedJob) {
    if (!job.result) return;
    await this.#answered;
    let clip = this.clips.find((c) => c.path === job.input);
    if (!clip) {
      const [item] = await backend.addVideos([job.input]).catch(() => []);
      if (!item?.info) {
        this.notify(`${job.name} isn't where it was any more, so it can't be opened here. Copy still works.`);
        return;
      }
      clip = this.#place(item, item.info);
    }
    clip.finish(job.result);
    clip.jobId = null;
    clip.error = null;
    this.selectedKey = clip.key;
    this.sheet = null;
  }

  /** A watch notice was clicked. Compressed clips: the one it names opens on
   *  the bench, ready to copy; several, or failures, open History. Clips the
   *  watch put on the bench: the one it names is selected. A pile: the
   *  question about it shows. */
  async openNotice(notice: NoticeClick) {
    if (notice.kind === "results") {
      const [only] = notice.paths;
      const job = notice.paths.length === 1 ? this.watched.find((j) => j.result?.output === only) : undefined;
      if (job) return this.openWatched(job);
      this.sheet = "history";
      return;
    }
    this.sheet = null;
    if (notice.kind === "pile") return this.refreshWatch();
    const clip = notice.paths.length === 1 ? this.clips.find((c) => c.path === notice.paths[0]) : undefined;
    if (clip) this.selectedKey = clip.key;
  }

  async copyWatched(job: WatchedJob) {
    if (!job.result) return;
    try {
      await backend.copyFile(job.result.output);
      job.copied = true;
      window.setTimeout(() => (job.copied = false), 2400);
    } catch (error) {
      this.notify(String(error));
    }
  }

  /** Follows the folder watch's jobs; true when the event was one of them. */
  #onWatched(event: JobEvent): boolean {
    if (event.type === "queued" && event.origin === "watch") {
      // A job the window already has from `bootstrap` isn't listed twice.
      if (this.watched.some((j) => j.id === event.id)) return true;
      const job = watchedJob({ id: event.id, input: event.input, status: "queued", percent: 0, result: null, error: null });
      this.watched = [job, ...this.watched].slice(0, 50);
      return true;
    }
    const job = this.watched.find((j) => j.id === event.id);
    if (!job) return false;
    switch (event.type) {
      case "started":
        job.status = "running";
        break;
      case "progress":
        job.status = "running";
        job.percent = event.percent;
        break;
      case "done":
        job.status = "done";
        job.result = event.result;
        if (this.sheet !== "history") this.unseen++;
        break;
      case "failed":
        job.status = "failed";
        job.error = event.error;
        if (this.sheet !== "history") this.unseen++;
        break;
      case "canceled":
        job.status = "canceled";
        break;
    }
    return true;
  }

  /** Looks for a newer release. At startup (`quietly`) a failure says nothing: being offline is normal. */
  async checkUpdate(quietly = false) {
    try {
      this.update = await backend.checkUpdate();
      if (!quietly && !this.update) this.notify(`Sub20 ${this.version} is the latest version.`);
    } catch (error) {
      if (!quietly) this.notify(`Could not check for updates: ${error}`);
    }
  }

  /** Downloads the update, stops any running jobs and restarts into the new version. */
  async installUpdate() {
    if (!this.update || this.updating) return;
    this.updating = true;
    try {
      await backend.installUpdate();
    } catch (error) {
      this.updating = false;
      this.notify(`The update did not install: ${error}. Try again, or download it from the Releases page.`);
    }
  }

  #answer = () => {};
  /** FFmpeg has answered once. Nothing is read before it has, so until then
   *  there is no clip on the bench to compress. */
  #answered = new Promise<void>((resolve) => (this.#answer = resolve));
  #ffmpegAsked = 0;
  /** The FFmpeg may be another one: its encoders are tested again once it runs. */
  #retest = false;

  /** Asks FFmpeg whether it runs. The last question's answer counts: an
   *  earlier one can still be waiting on the folder used before. */
  async checkFfmpeg(): Promise<boolean> {
    const asked = ++this.#ffmpegAsked;
    const ffmpeg = await backend.ffmpegStatus();
    if (asked === this.#ffmpegAsked) this.#tookFfmpeg(ffmpeg);
    return ffmpeg.found;
  }

  #tookFfmpeg(ffmpeg: FfmpegStatus) {
    const missed = this.ffmpeg?.found === false;
    this.ffmpeg = ffmpeg;
    this.#answer();
    if (!ffmpeg.found) return;
    if (this.#retest || !this.report) void this.loadReport(this.#retest);
    this.#retest = false;
    // What couldn't be read without it.
    if (missed) void this.add(this.#benchUnread.map((clip) => clip.path), { select: false });
  }

  /** Downloads the offered FFmpeg, then gets the encoder report as a found FFmpeg would. */
  async downloadFfmpeg() {
    if (this.fetching) return;
    this.fetchError = null;
    this.fetching = { stage: "downloading", fraction: 0, received: 0 };
    try {
      const fetched = await backend.downloadFfmpeg((progress) => (this.fetching = progress));
      this.#ffmpegAsked++; // An answer still on its way is about the FFmpeg before.
      this.#retest = true;
      this.#tookFfmpeg(fetched.ffmpeg);
      this.ffmpegNotice = fetched.notice;
      if (!fetched.ffmpeg.found) this.fetchError = "FFmpeg was installed but won't start. Install it yourself, or choose its folder.";
    } catch (error) {
      this.fetchError = String(error);
    } finally {
      this.fetching = null;
    }
  }

  async loadReport(refresh: boolean) {
    try {
      this.report = await backend.encoders(refresh);
      this.replanAll(); // The plans depend on which encoder runs.
    } catch (error) {
      this.notify(String(error));
    }
  }

  loadProfile(name: string) {
    const profile = this.settings?.profiles.find((p) => p.name === name);
    if (!profile) return;
    this.options = normalizeOptions(profile.options);
    this.profile = name;
  }

  /** Starts from the options the app last closed with. */
  #restore(options: EncodeOptions) {
    this.options = normalizeOptions(options);
    const same = JSON.stringify($state.snapshot(this.options));
    this.profile = this.settings?.profiles.find((p) => JSON.stringify(normalizeOptions(p.options)) === same)?.name ?? null;
  }

  #benchTimer = 0;
  #benchSaving: Promise<void> = Promise.resolve();

  /** The clips not yet finished, as the bench keeps them. */
  get #benchNow(): BenchClip[] {
    const now = this.clips
      .filter((clip) => clip.status !== "done")
      .map((clip) => ({ path: clip.path, trim: clip.trim, outputName: clip.outputName, leftOut: clip.leftOut }));
    const paths = new Set(now.map((clip) => clip.path));
    return [...now, ...this.#benchUnread.filter((kept) => !paths.has(kept.path))];
  }

  /** What the bench is to get but hasn't: the saved bench and the videos
   *  Sub20 was opened with, until each is read, and what arrives while no
   *  FFmpeg has said it runs. In every save, so neither closing the window
   *  early nor a bad start loses one. */
  #benchUnread = $state.raw<BenchClip[]>([]);

  #keep(paths: string[]) {
    const known = new Set(this.#benchUnread.map((clip) => clip.path));
    const more = paths.filter((path) => !known.has(path));
    this.#benchUnread = [...this.#benchUnread, ...more.map((path) => ({ path, trim: null, outputName: null, leftOut: false }))];
  }

  /** Keeps the unfinished clips for the next launch or the next window
   *  (plan 7's 7.13), a moment after the bench changes, one save at a time. */
  #keepBench() {
    if (!backend.saveBench) return;
    $effect.root(() => {
      $effect(() => {
        const clips = this.#benchNow;
        window.clearTimeout(this.#benchTimer);
        this.#benchTimer = window.setTimeout(() => this.#saveBench(clips), 400);
      });
    });
  }

  #saveBench(clips: BenchClip[]) {
    this.#benchSaving = this.#benchSaving
      .then(() => backend.saveBench?.(clips))
      .catch((error) => console.warn("could not keep the bench", error));
    return this.#benchSaving;
  }

  /** The window's own close button: the bench is saved before it goes. */
  async closeWindow() {
    if (backend.saveBench) {
      window.clearTimeout(this.#benchTimer);
      await this.#saveBench(this.#benchNow);
    }
    await backend.closeWindow();
  }

  /** Saves the options a second after they stop changing, for the next launch. */
  #rememberOptions() {
    let timer = 0;
    let first = true;
    $effect.root(() => {
      $effect(() => {
        const options = $state.snapshot(this.options);
        if (first) {
          first = false;
          return;
        }
        window.clearTimeout(timer);
        timer = window.setTimeout(() => void this.saveSettings((s) => (s.lastOptions = options)), 1000);
      });
    });
  }

  /** Puts what a bug report needs on the clipboard: versions, encoders, crashes and the shown job's log. */
  async copyDiagnostics() {
    try {
      await backend.copyDiagnostics($state.snapshot(this.selected?.log ?? []));
      this.notify("Diagnostics copied. Paste them into a bug report on GitHub.");
    } catch (error) {
      this.notify(`Could not copy the diagnostics: ${error}`);
    }
  }

  notify(text: string) {
    const id = ++this.#noticeId;
    this.notices.push({ id, text });
    window.setTimeout(() => this.dismiss(id), 7000);
  }

  dismiss(id: number) {
    this.notices = this.notices.filter((notice) => notice.id !== id);
  }

  async choose() {
    const paths = await backend.pickVideos();
    if (paths.length) await this.add(paths);
  }

  /** Adds every video in a folder and its subfolders. */
  async chooseFolder() {
    const folder = await backend.pickFolder();
    if (folder) await this.add([folder]);
  }

  /** Adds what was dropped or chosen. Folders are searched first (with their
   *  subfolders); then the files are read six at a time, and each joins the
   *  list once it and every file before it are read, so the list fills in
   *  name order while the rest are still being read. `select: false` leaves
   *  the selection alone unless nothing is selected. A clip the saved bench
   *  had gets back what was kept with it. */
  async add(paths: string[], { select = true }: { select?: boolean } = {}) {
    if (!paths.length) return;
    this.#adding++;
    const refused: Added[] = [];
    let failure: unknown = null;
    let first = true;
    // Not read, which says nothing about the file: these stay in `#benchUnread`.
    const unread = new Set<string>();
    try {
      const found = await backend.findVideos(paths);
      if (found.capped) this.notify(`Added the first ${found.files.length} videos. Drop a smaller folder for the rest.`);
      if (!this.ffmpeg?.found) {
        this.#keep(found.files);
        await this.#answered;
      }
      const files = found.files.filter((path) => !this.clips.some((clip) => clip.path === path));
      const read: (Added[] | undefined)[] = new Array(files.length);
      let shown = 0;
      const take = (item: Added) => {
        if (!item.info) {
          refused.push(item);
          return;
        }
        if (this.clips.some((clip) => clip.path === item.path)) return;
        const clip = this.#place(item, item.info);
        if (first && (select || !this.selectedKey)) this.selectedKey = clip.key;
        first = false;
      };
      let next = 0;
      const reader = async () => {
        while (next < files.length) {
          const index = next++;
          // Lite reads without FFmpeg.
          const runs = this.ffmpeg?.found || !backend.can.ffmpeg;
          if (!runs) this.#keep([files[index]]);
          try {
            read[index] = await backend.addVideos([files[index]]);
            if (!runs && !read[index]![0]?.info) unread.add(files[index]);
          } catch (error) {
            unread.add(files[index]);
            failure ??= error;
            read[index] = [];
          }
          while (shown < files.length && read[shown]) read[shown++]!.forEach(take);
        }
      };
      await Promise.all(Array.from({ length: Math.min(ADD_AT_ONCE, files.length) }, reader));
      // Refused, or did FFmpeg stop running meanwhile? A folder chosen in
      // Settings is used before anyone has asked whether its FFmpeg runs.
      if (backend.can.ffmpeg && refused.some((item) => !unread.has(item.path)) && !(await this.checkFfmpeg())) {
        for (const { path } of refused) unread.add(path);
        this.#keep(refused.map((item) => item.path));
      }
      // Only what was looked at: a saved bench can hold more than one search returns.
      const over = new Set(found.files.filter((path) => !unread.has(path)));
      this.#benchUnread = this.#benchUnread.filter((clip) => !over.has(clip.path));
    } catch (error) {
      failure ??= error;
    } finally {
      this.#adding--;
    }
    if (failure) {
      this.notify(String(failure));
      await this.checkFfmpeg();
    }
    const rejected = refused.filter((item) => !unread.has(item.path)).map((item) => item.name);
    if (rejected.length === 1) this.notify(`${rejected[0]} is not a video this app can read.`);
    else if (rejected.length > 1) this.notify(`${rejected.length} files are not videos this app can read.`);
    // The empty bench says what FFmpeg needs; one with clips on it doesn't.
    else if (unread.size && !failure && !this.ffmpeg?.found && this.clips.length)
      this.notify("FFmpeg isn't running, so new videos can't be read yet. Settings says why.");
  }

  /** Puts a video that was read on the bench, with what the saved bench
   *  kept for it, unless it got there meanwhile. */
  #place(item: Added, info: MediaInfo): Clip {
    const there = this.clips.find((clip) => clip.path === item.path);
    if (there) return there;
    const clip = new Clip(item.path, item.name, info);
    const kept = this.#benchUnread.find((kept) => kept.path === item.path);
    if (kept) {
      // The file may have changed length since; a trim that no longer fits
      // keeps all of it.
      const trim = kept.trim;
      if (trim && trim.start >= 0 && trim.end <= clip.duration + 0.05 && trim.end - trim.start >= MIN_KEEP) {
        clip.start = trim.start;
        clip.end = Math.min(trim.end, clip.duration);
      }
      clip.outputName = kept.outputName;
      clip.leftOut = kept.leftOut;
      this.#benchUnread = this.#benchUnread.filter((other) => other !== kept);
    }
    this.clips.push(clip);
    this.replan(clip, 0);
    this.#queueThumbs(clip);
    return clip;
  }

  /** Filmstrips wait their turn, two at a time, the selected video's first:
   *  each runs several FFmpeg processes, and thirty at once starved
   *  everything else. */
  #thumbQueue: Clip[] = [];
  #thumbsRunning = 0;

  #queueThumbs(clip: Clip) {
    this.#thumbQueue.push(clip);
    this.#pumpThumbs();
  }

  #pumpThumbs() {
    while (this.#thumbsRunning < THUMBS_AT_ONCE && this.#thumbQueue.length) {
      const selected = this.#thumbQueue.findIndex((clip) => clip.key === this.selectedKey);
      const [clip] = this.#thumbQueue.splice(Math.max(0, selected), 1);
      // Removed from the list while it waited.
      if (!this.clips.some((c) => c.key === clip.key)) continue;
      this.#thumbsRunning++;
      void this.#loadThumbs(clip).finally(() => {
        this.#thumbsRunning--;
        this.#pumpThumbs();
      });
    }
  }

  async #loadThumbs(clip: Clip) {
    const ratio = clip.info.displayWidth / Math.max(1, clip.info.displayHeight);
    // Enough tiles to fill a wide timeline: fewer for landscape, more for portrait.
    const count = Math.round(Math.min(32, Math.max(10, 22 / ratio)));
    // Empty places fill in as each thumbnail arrives.
    clip.thumbs = Array(count).fill("");
    try {
      clip.thumbs = await backend.filmstrip(clip.path, clip.duration, count, (index, url) => {
        const next = [...clip.thumbs];
        next[index] = url;
        clip.thumbs = next;
      });
    } catch {
      clip.thumbs = [];
    }
  }

  select(clip: Clip) {
    this.selectedKey = clip.key;
  }

  /** Moves the selection up or down the list. */
  step(offset: number) {
    const current = this.selected;
    if (!current) return;
    const index = this.clips.indexOf(current) + offset;
    if (index >= 0 && index < this.clips.length) this.selectedKey = this.clips[index].key;
  }

  remove(clip: Clip) {
    if (clip.busy && clip.jobId) void backend.cancel(clip.jobId);
    forget(clip);
    const index = this.clips.indexOf(clip);
    this.clips = this.clips.filter((other) => other !== clip);
    if (this.selectedKey === clip.key) {
      this.selectedKey = (this.clips[index] ?? this.clips[index - 1])?.key ?? null;
    }
  }

  /** Leaves a clip out of "Compress", or puts it back in; its trim and name stay. */
  toggleLeftOut(clip: Clip) {
    if (clip.busy || clip.status === "done") return;
    clip.leftOut = !clip.leftOut;
  }

  /** Ticks every clip that could be compressed, or clears them all. */
  includeAll(included: boolean) {
    for (const clip of this.compressible) clip.leftOut = !included;
  }

  clearFinished() {
    for (const clip of this.clips) if (clip.status === "done") forget(clip);
    this.clips = this.clips.filter((clip) => clip.status !== "done");
    if (!this.clips.some((clip) => clip.key === this.selectedKey)) this.selectedKey = this.clips[0]?.key ?? null;
  }

  /** Sets a clip's trim, keeping it inside the video and at least MIN_KEEP long. */
  setTrim(clip: Clip, start: number, end: number) {
    // A replaced original is in the bin: there is nothing left to trim.
    if (clip.busy || clip.result?.replacedOriginal) return;
    const least = Math.min(MIN_KEEP, clip.duration);
    start = Math.min(Math.max(0, start), clip.duration - least);
    end = Math.min(clip.duration, end);
    // Too short: the handle that moved stops short of the other, which stays put
    // (pushing it on let each further key press walk both handles along).
    if (end - start < least) {
      if (end === clip.end) start = Math.max(0, end - least);
      else end = start + least;
    }
    if (start === clip.start && end === clip.end) return;
    clip.start = start;
    clip.end = end;
    // Changing the cut makes an earlier result stale.
    if (clip.status !== "ready") this.reset(clip);
    this.replan(clip);
  }

  /** Loads a finished result's filmstrip and keyframes, once per file. */
  async loadResultTrack(clip: Clip) {
    const result = clip.result;
    if (!result || clip.resultTrack === result.output) return;
    clip.resultTrack = result.output;
    const current = () => clip.result === result;
    if (backend.can.cut) {
      backend
        .keyframes(result.output)
        .then((keyframes) => current() && (clip.keyframes = keyframes))
        .catch(() => {}); // Unknown keyframes: the handles stay put.
    }
    const ratio = result.width / Math.max(1, result.height);
    const count = Math.round(Math.min(32, Math.max(10, 22 / ratio)));
    clip.resultThumbs = Array(count).fill("");
    try {
      const strip = await backend.filmstrip(result.output, result.duration, count, (index, url) => {
        if (!current()) return;
        const next = [...clip.resultThumbs];
        next[index] = url;
        clip.resultThumbs = next;
      });
      if (current()) clip.resultThumbs = strip;
    } catch {
      if (current()) clip.resultThumbs = [];
    }
  }

  /** Sets the part of a finished result to keep. In an MKV the start moves
   *  back to a keyframe, because the cut copies the file and Matroska can
   *  only start on one; an MP4 has no keyframes listed and starts anywhere. */
  setCut(clip: Clip, start: number, end: number) {
    const result = clip.result;
    if (!result || clip.cutting || !clip.keyframes) return;
    const least = Math.min(MIN_KEEP, result.duration);
    start = Math.max(0, start);
    end = Math.min(result.duration, end);
    // As in setTrim: the handle that moved stops short of the other, which stays put.
    if (end - start < least) {
      if (end === clip.cutEnd) start = Math.max(0, end - least);
      else end = Math.min(result.duration, start + least);
    }
    clip.cutStart = snapStart(clip.keyframes, Math.min(start, end - least));
    clip.cutEnd = end;
  }

  /** Cuts the finished result to what its handles keep, without compressing
   *  it again. The original's trim moves with it, so Compress again starts
   *  from the same part. */
  async cut(clip: Clip) {
    const result = clip.result;
    if (!result || !clip.cutPending || clip.cutting) return;
    const { cutStart, cutEnd } = clip;
    clip.cutting = true;
    try {
      const cut = await backend.cutResult(result.output, cutStart, cutEnd);
      if (clip.result !== result) return;
      const offset = clip.start;
      clip.start = Math.min(clip.duration, offset + cut.start);
      clip.end = Math.min(clip.duration, offset + cutEnd);
      clip.result = { ...$state.snapshot(result), output: cut.output, sizeBytes: cut.sizeBytes, duration: cut.duration, shortOf: null, stopped: null };
      clip.cutStart = 0;
      clip.cutEnd = cut.duration;
      clip.resultThumbs = [];
      clip.keyframes = null;
      clip.resultTrack = null;
      this.replan(clip, 0);
      if (cut.note) this.notify(cut.note);
    } catch (error) {
      this.notify(String(error));
    } finally {
      clip.cutting = false;
    }
  }

  /** Puts a finished or failed clip back in line. */
  reset(clip: Clip) {
    forget(clip);
    clip.status = "ready";
    clip.result = null;
    clip.error = null;
    clip.percent = 0;
    clip.eta = null;
    clip.phase = null;
    clip.retries = 0;
    clip.fallback = null;
    clip.jobId = null;
  }

  /** Recomputes what the encode will look like, shortly after the last change. */
  replan(clip: Clip, delay = 60) {
    window.clearTimeout(this.#planTimers.get(clip.key));
    const run = async () => {
      const { start, end } = clip;
      try {
        const plan = await backend.estimate($state.snapshot(clip.info), clip.trim, $state.snapshot(this.options));
        if (clip.start !== start || clip.end !== end) return; // Stale answer.
        clip.plan = plan;
        clip.planError = null;
      } catch (error) {
        clip.plan = null;
        clip.planError = String(error);
      }
    };
    this.#planTimers.set(clip.key, window.setTimeout(run, delay));
  }

  replanAll() {
    for (const clip of this.clips) if (!clip.busy) this.replan(clip);
  }

  async compress() {
    const clips = this.pending;
    if (!clips.length) return;
    const options = $state.snapshot(this.options);
    for (const clip of clips) {
      this.reset(clip);
      clip.status = "queued";
      clip.log = [];
    }
    try {
      const ids = await backend.compress(
        clips.map((clip) => ({ path: clip.path, trim: clip.trim, options, outputName: clip.outputName })),
      );
      ids.forEach((id, index) => {
        clips[index].jobId = id;
        this.#byJob.set(id, clips[index]);
      });
      const early = this.#early;
      this.#early = [];
      for (const event of early) this.#onJob(event);
    } catch (error) {
      for (const clip of clips) {
        clip.status = "failed";
        clip.error = String(error);
      }
      await this.checkFfmpeg();
    }
  }

  async cancel(clip: Clip) {
    if (clip.jobId) await backend.cancel(clip.jobId);
  }

  async cancelAll() {
    await backend.cancelAll();
  }

  /** How a finished clip gets to Discord here: the clipboard on the desktop,
   *  the share sheet on a phone, a download in other browsers. */
  get handOff(): "copy" | "share" | "download" {
    return backend.can.copyFile ? "copy" : backend.can.share ? "share" : "download";
  }

  /** Puts a finished clip on the clipboard for pasting into Discord, or
   *  shares or downloads it where there is no clipboard for files. */
  async copy(clip: Clip) {
    if (!clip.result) return;
    try {
      const output = clip.result.output;
      if (this.handOff === "share") return await backend.share!(output);
      await (this.handOff === "download" ? backend.download!(output) : backend.copyFile(output));
      clip.copied = true;
      window.setTimeout(() => (clip.copied = false), 2400);
    } catch (error) {
      this.notify(String(error));
    }
  }

  /** Drags a finished clip out of the window, into Discord or a folder. */
  async dragOut(clip: Clip) {
    if (!clip.result) return;
    const thumb = clip.thumbs[Math.floor(clip.thumbs.length / 2)] || null;
    try {
      await backend.dragOut(clip.result.output, thumb);
    } catch (error) {
      this.notify(String(error));
    }
  }

  /** The extension the result has or will have, with its dot. */
  extensionOf(clip: Clip): string {
    if (clip.result) return clip.result.output.slice(clip.result.output.lastIndexOf("."));
    if (this.options.audioOnly) return this.options.audio === "opus" && this.options.container === "mkv" ? ".opus" : ".m4a";
    return `.${this.options.container}`;
  }

  /** The name the result has or will get, without its extension. */
  outputStem(clip: Clip): string {
    if (clip.result) {
      const file = baseName(clip.result.output);
      return file.slice(0, file.lastIndexOf("."));
    }
    return clip.outputName ?? this.defaultStem(clip);
  }

  /** The name a result gets when none was typed. */
  defaultStem(clip: Clip): string {
    const stem = clip.name.replace(/\.[^.]+$/, "");
    if (this.settings?.outputMode === "replace") return stem;
    if (this.options.audioOnly) return `${stem}-audio`;
    if (this.options.videoKbps) return `${stem}-${this.options.videoKbps}k`;
    return `${stem}-${plain(this.options.targetMb)}mb`;
  }

  /**
   * Sets what a clip's result is called. A finished clip's file is renamed
   * on disk; otherwise the name is used when it is compressed. An empty name
   * goes back to the default.
   */
  async rename(clip: Clip, typed: string) {
    this.renaming = null;
    const name = typed.trim();
    if (clip.result) {
      if (!name || name === this.outputStem(clip)) return;
      try {
        const output = await backend.renameResult(clip.result.output, name);
        clip.result = { ...clip.result, output };
        clip.outputName = this.outputStem(clip);
      } catch (error) {
        this.notify(String(error));
      }
      return;
    }
    if (clip.busy) return;
    clip.outputName = name && name !== this.defaultStem(clip) ? name : null;
  }

  async saveSettings(change: (settings: Settings) => void) {
    // One save at a time, each starting from what the last one stored, so
    // two quick changes can't overwrite each other.
    const turn = this.#saving.then(() => this.#save(change));
    this.#saving = turn.catch(() => {});
    return turn;
  }

  async #save(change: (settings: Settings) => void) {
    if (!this.settings) return;
    const next = structuredClone($state.snapshot(this.settings));
    change(next);
    try {
      const { ffmpegFolder, disabledEncoders } = this.settings;
      this.settings = await backend.saveSettings(next);
      if (String(this.settings.disabledEncoders) !== String(disabledEncoders)) this.replanAll();
      if (this.settings.ffmpegFolder !== ffmpegFolder) {
        this.#retest = true;
        void this.checkFfmpeg(); // The next save doesn't wait for its answer.
      }
    } catch (error) {
      this.notify(String(error));
    }
  }

  #onJob(event: JobEvent) {
    if (this.#onWatched(event)) return;
    const clip = this.#byJob.get(event.id);
    if (!clip) {
      // An event that beat the reply to `compress` (the watch's own jobs were
      // taken above). Keep it until the ids are known.
      if (this.clips.some((c) => c.status === "queued" && !c.jobId)) this.#early.push(event);
      return;
    }
    if (clip.jobId !== event.id) return; // From an earlier run of this clip.
    switch (event.type) {
      case "queued":
        clip.status = "queued";
        break;
      case "started":
        clip.status = "running";
        clip.encoder = event.encoder;
        break;
      case "progress":
        clip.status = "running";
        clip.phase = event.phase;
        clip.percent = event.percent;
        clip.eta = event.etaSeconds;
        break;
      case "log":
        clip.log = [...clip.log.slice(-(LOG_LINES - 1)), event.line];
        break;
      case "fallback":
        clip.fallback = { from: event.from, to: event.to };
        clip.encoder = event.to;
        break;
      case "retry":
        clip.retries = event.attempt;
        clip.percent = 0;
        clip.eta = null;
        break;
      case "done":
        clip.finish(event.result);
        this.#byJob.delete(event.id);
        // Removed while it finished: nothing shows the result.
        if (!this.clips.includes(clip)) forget(clip);
        break;
      case "failed":
        clip.status = "failed";
        clip.error = event.error;
        this.#byJob.delete(event.id);
        break;
      case "canceled":
        clip.status = "canceled";
        clip.percent = 0;
        this.#byJob.delete(event.id);
        this.replan(clip, 0); // What changed while it was busy skipped it.
        break;
    }
  }
}

export const app = new App();
