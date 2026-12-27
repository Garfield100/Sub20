// Mirrors of the Rust types in `crates/core`. Field names follow serde's
// camelCase output.

export type Codec = "h264" | "hevc" | "av1";
export type AudioChoice = "opus" | "aac" | "none";
export type Container = "mp4" | "mkv";
export type Effort = "p1" | "p2" | "p3" | "p4" | "p5" | "p6" | "p7" | "max";
export type Tune = "hq" | "ll" | "ull" | "lossless";

export interface MediaInfo {
  duration: number;
  sizeBytes: number;
  hasVideo: boolean;
  hasAudio: boolean;
  width: number;
  height: number;
  displayWidth: number;
  displayHeight: number;
  rotation: number;
  fps: number | null;
  videoCodec: string | null;
  pixelFormat: string | null;
  videoKbps: number | null;
  audioCodec: string | null;
  audioKbps: number | null;
  audioChannels: number | null;
  /** How many audio tracks can be used; the facts above describe the first of them. */
  audioTracks: number;
  /** The audio tracks that can't be decoded, by their place among the file's. */
  unreadableAudio: number[];
  /** High dynamic range, turned into ordinary colour when compressed. */
  hdr: "pq" | "hlg" | null;
}

export interface Trim {
  start: number;
  end: number;
}

export interface EncodeOptions {
  targetMb: number;
  videoKbps: number | null;
  /** Optional CQ/CRF first attempt (1–51, lower is better); null keeps normal size fitting only. */
  cq: number | null;
  /** Slider value retained while `cq` is null, so turning the attempt off does not forget it. */
  cqValue: number;
  codec: Codec;
  encoder: string | null;
  audio: AudioChoice;
  audioKbps: number;
  effort: Effort;
  tune: Tune;
  container: Container;
  autoResolution: boolean;
  minAutoHeight: number;
  maxShortSide: number | null;
  maxWidth: number | null;
  maxHeight: number | null;
  maxFps: number | null;
  audioOnly: boolean;
  fastFinalize: boolean;
  hardwareDecode: boolean;
  /** Mix every audio track into one, so a mic on its own track is kept. */
  mixAudio: boolean;
}

export type Quality = "sharp" | "good" | "soft" | "rough";

export interface Plan {
  start: number;
  duration: number;
  trimmed: boolean;
  targetBytes: number | null;
  videoKbps: number;
  audio: "opus" | "aac" | null;
  audioKbps: number;
  width: number;
  height: number;
  scaled: boolean;
  fpsCap: number | null;
  quality: Quality;
  expectedBytes: number;
  notes: string[];
}

export interface JobResult {
  output: string;
  sizeBytes: number;
  originalBytes: number;
  duration: number;
  /**
   * The length it was to have, when the source gave out clearly before it or the result has no picture at all. The original is kept then.
   * Equal to `duration`, without `stopped`: the trim begins in a gap of the picture, so the result may begin with a later one.
   */
  shortOf: number | null;
  /** Set with `shortOf` when the result is as long as planned and only one of its tracks gave out, `at` seconds in. */
  stopped: { track: "picture" | "sound"; at: number } | null;
  width: number;
  height: number;
  videoKbps: number;
  audioKbps: number;
  encoder: string;
  hardware: boolean;
  fellBackFrom: string | null;
  attempts: number;
  elapsedSeconds: number;
  targetMb: number | null;
  /** The source went to the Recycle Bin and this file took its place. */
  replacedOriginal: boolean;
}

export type Phase = "analyzing" | "analysis" | "encoding" | "finalizing";
export type Origin = "manual" | "watch";

export type JobEvent =
  | { type: "queued"; id: string; input: string; origin: Origin }
  | { type: "started"; id: string; encoder: string; hardware: boolean; videoKbps: number; width: number; height: number }
  | { type: "progress"; id: string; phase: Phase; percent: number; speed: number | null; etaSeconds: number | null; outBytes: number }
  | { type: "log"; id: string; line: string }
  | { type: "fallback"; id: string; from: string; to: string; reason: string }
  | { type: "retry"; id: string; attempt: number; overPercent: number; videoKbps: number }
  | { type: "done"; id: string; result: JobResult }
  | { type: "failed"; id: string; error: string }
  | { type: "canceled"; id: string };

export interface Profile {
  name: string;
  options: EncodeOptions;
}

export type OutputMode = "sameFolder" | "folder" | "replace";
export type Originals = "keep" | "delete" | "move";
export type Existing = "newOnly" | "processExisting";

export interface WatchSettings {
  enabled: boolean;
  folder: string | null;
  profile: string | null;
  outputMode: OutputMode;
  outputFolder: string | null;
  originals: Originals;
  existing: Existing;
  recursive: boolean;
  stableSeconds: number;
  pollSeconds: number;
  /** A system notification when a watched clip is ready (held during games). */
  notify: boolean;
  /** Compress a new clip straight away; off puts it on the bench to trim first. */
  compress: boolean;
  /** Closing the window leaves the watch running from the tray (`can.tray`). */
  keepWatching: boolean;
  /** Start in the tray at sign-in (`can.tray`); only with `keepWatching`, which the shell's `tidy()` enforces. */
  startAtSignIn: boolean;
}

export interface Settings {
  profiles: Profile[];
  defaultProfile: string;
  sizes: number[];
  disabledEncoders: string[];
  outputMode: OutputMode;
  outputFolder: string | null;
  historyEnabled: boolean;
  historyKeepDays: number;
  parallelJobs: number;
  ffmpegFolder: string | null;
  watch: WatchSettings;
  checkUpdates: boolean;
  lastOptions: EncodeOptions | null;
}

export type Family = "nvenc" | "qsv" | "amf" | "mf" | "vaapi" | "cpu";
export type EncoderState = "works" | "failed" | "missing" | "elsewhere";

export interface EncoderStatus {
  name: string;
  label: string;
  codec: Codec;
  family: Family;
  familyLabel: string;
  /** Whether the engine has a confirmed constant-quality mapping for this encoder. */
  supportsCq: boolean;
  state: EncoderState;
  detail: string | null;
  device: string | null;
}

export interface Report {
  encoders: EncoderStatus[];
  ffmpegVersion: string | null;
  checkedAt: number;
  /** This FFmpeg can turn HDR into ordinary colour. */
  toneMap: boolean;
}

export interface HistoryEntry {
  id: string;
  finishedAt: number;
  input: string;
  trimmed: boolean;
  origin: Origin;
  result: JobResult;
}

export interface WatchStatus {
  running: boolean;
  folder: string | null;
  lastScan: number;
  inProgress: number;
  done: number;
  failed: number;
  /** Clips put on the bench since the app opened. */
  benched: number;
  problem: string | null;
  /** Clips that arrived while Sub20 wasn't watching, or were there before, held for a question; 0 when none. */
  waiting: number;
  /** Paused for this session: set up, but not looking at the folder. */
  paused: boolean;
}

/** A recording app's clip folder, offered as a one-click watch. */
export interface ClipFolder {
  app: string;
  path: string;
  /** Clips land in a subfolder per game. */
  recursive: boolean;
}

export interface FfmpegStatus {
  found: boolean;
  version: string | null;
  folder: string | null;
  /** Why the FFmpeg in `folder` would not start, when it was found but won't run (`found` is then false). */
  problem: string | null;
}

export interface Bootstrap {
  settings: Settings;
  version: string;
  /** Videos the app was started with ("Open with Sub20"). */
  openedWith: string[];
  /** FFmpeg ships inside this build. */
  bundled: boolean;
  /** The bundled FFmpeg's licence and origin, as a file. */
  ffmpegNotice: string | null;
  /** The FFmpeg this system can download when it has none. */
  ffmpegOffer: FfmpegOffer | null;
  /** This session's watch jobs, newest first, kept by the shell so a
   *  window built again after closing still lists them. */
  watched: ShellWatchedJob[];
  /** A watch notice clicked while there was no window: what it opens. */
  notice: NoticeClick | null;
  /** The bench as it was left, with what the watch put on it meanwhile. */
  bench: BenchClip[];
}

/** What a click on a watch notice opens (`notify::Clicked` in the shell):
 *  compressed clips (none named for failures), clips the watch put on the
 *  bench, or the question about a pile. */
export type NoticeClick =
  | { kind: "results"; paths: string[] }
  | { kind: "bench"; paths: string[] }
  | { kind: "pile" };

/** A clip waiting on the bench, as saved (`sub20_core::bench::BenchClip`). */
export interface BenchClip {
  path: string;
  trim: Trim | null;
  outputName: string | null;
  leftOut: boolean;
}

/** Mirrors `sub20_core::watched::WatchedJob`. */
export interface ShellWatchedJob {
  id: string;
  input: string;
  status: "queued" | "running" | "done" | "failed" | "canceled";
  percent: number;
  result: JobResult | null;
  error: string | null;
}

/** An FFmpeg Sub20 can download (`fetch::Offer`). */
export interface FfmpegOffer {
  version: string;
  builder: string;
  source: string;
  files: { name: string; url: string; sha256: string }[];
}

/** How a download of FFmpeg is going. */
export interface Fetching {
  stage: "downloading" | "checking" | "installing";
  /** 0 to 1, when the size is known. */
  fraction: number | null;
  /** Bytes so far. */
  received: number;
}

export interface Fetched {
  ffmpeg: FfmpegStatus;
  /** FFmpeg's licence and origin, as a file. */
  notice: string;
}

export interface Added {
  path: string;
  name: string;
  info: MediaInfo | null;
  /** Where to load the video from, when not through the asset protocol. */
  playUrl: string | null;
  error: string | null;
}

export interface CompressRequest {
  path: string;
  trim: Trim | null;
  options: EncodeOptions;
  /** What to call the result, as typed; null uses name-20mb. */
  outputName: string | null;
}

export type DropEvent = { type: "over" } | { type: "leave" } | { type: "drop"; paths: string[] };

/// Everything the window asks of the app. Implemented once for Tauri and
/// once as an in-browser stand-in for design work.
/**
 * Who draws the window frame. "custom": the app draws its own title bar
 * and window buttons (Windows). "native": the system frame (Linux, and
 * Sub20 Lite in a browser).
 */
export type Frame = "custom" | "native";

/** A newer release on the update feed. */
export interface UpdateInfo {
  version: string;
  notes: string | null;
}

/** What a backend can do; the window hides what it can't. The desktop app
 *  can do everything except `share`; Sub20 Lite in a browser can't reach
 *  files, folders or FFmpeg. */
/** Mirrors `sub20_core::crawl::Found`. */
export interface Found {
  files: string[];
  /** The search stopped at 1,000 videos. */
  capped: boolean;
}

export interface Capabilities {
  /** Watch a folder and compress what lands in it. */
  watch: boolean;
  /** Move the original to the bin and take its name. */
  replace: boolean;
  /** Rename a finished file, show it in its folder, choose where results go. */
  files: boolean;
  /** Choose and test encoders. */
  encoders: boolean;
  /** FFmpeg: find, choose or download it, and show its log. */
  ffmpeg: boolean;
  /** Put a finished file on the clipboard. */
  copyFile: boolean;
  /** Drag a finished file out of the window. */
  dragOut: boolean;
  /** Updates from inside the app. */
  updates: boolean;
  /** Save a result through the browser's download. */
  download: boolean;
  /** Hand a result to another app (phones), through the system's share sheet. */
  share: boolean;
  /** Keep a history of what was compressed, and show it. */
  history: boolean;
  /** Cut a finished result shorter without compressing it again. */
  cut: boolean;
  /** Mix every sound track into one. */
  mixAudio: boolean;
  /** Keep watching from the tray after the window closes (Windows only;
   *  Linux keeps today's behaviour, plan 7). */
  tray: boolean;
}

export const DESKTOP: Capabilities = {
  watch: true, replace: true, files: true, encoders: true, ffmpeg: true, copyFile: true, dragOut: true, updates: true,
  download: false, share: false, history: true, cut: true, mixAudio: true, tray: true,
};

/** A finished cut (`sub20_core::cut::Cut`). */
export interface Cut {
  /** The result's own path, or a free name beside it when both were kept. */
  output: string;
  sizeBytes: number;
  duration: number;
  /** Where the cut starts in the uncut result, after snapping to a keyframe. */
  start: number;
  /** Why both files were kept, when they were. */
  note: string | null;
}

export interface Backend {
  readonly demo: boolean;
  readonly frame: Frame;
  readonly can: Capabilities;
  /** Saves a finished result as a download (`can.download`). */
  download?(path: string): Promise<void>;
  /** Hands a finished result to the share sheet (`can.share`). */
  share?(path: string): Promise<void>;
  minimize(): Promise<void>;
  toggleMaximize(): Promise<void>;
  closeWindow(): Promise<void>;
  /** Calls back with whether the window is maximized, now and on each change. */
  onMaximized(handler: (maximized: boolean) => void): Promise<() => void>;
  /** What the window needs to show itself. It never waits for FFmpeg. */
  bootstrap(): Promise<Bootstrap>;
  /** Whether FFmpeg runs, asked of FFmpeg itself, so it can take ten seconds. */
  ffmpegStatus(): Promise<FfmpegStatus>;
  /** Downloads the offered FFmpeg, checks it against its pin and installs it. */
  downloadFfmpeg(onProgress: (progress: Fetching) => void): Promise<Fetched>;
  /** The files to add for dropped or chosen paths: a folder is searched with its subfolders. */
  findVideos(paths: string[]): Promise<Found>;
  /** Reads each file's facts. The window sends a few at a time. */
  addVideos(paths: string[]): Promise<Added[]>;
  /** Thumbnail URLs, in order. `onThumb` hears each one as soon as it is made. */
  filmstrip(path: string, duration: number, count: number, onThumb: (index: number, url: string) => void): Promise<string[]>;
  /** A URL the `<video>` element can try to play, or null when there is none. */
  videoUrl(path: string): string | null;
  /** One still frame as an image URL. */
  previewFrame(path: string, at: number): Promise<string>;
  estimate(info: MediaInfo, trim: Trim | null, options: EncodeOptions): Promise<Plan>;
  compress(jobs: CompressRequest[]): Promise<string[]>;
  cancel(id: string): Promise<void>;
  cancelAll(): Promise<void>;
  saveSettings(settings: Settings): Promise<Settings>;
  encoders(refresh: boolean): Promise<Report>;
  historyList(): Promise<HistoryEntry[]>;
  historyRemove(id: string): Promise<void>;
  historyClear(): Promise<void>;
  watchStatus(): Promise<WatchStatus>;
  /** Compress the clips held for the question, or skip them. */
  watchDecide(compress: boolean): Promise<WatchStatus>;
  /** Pause the watch until resumed or Sub20 starts again, or resume it. */
  watchPause(paused: boolean): Promise<WatchStatus>;
  /** Recording apps' clip folders found on this machine (Windows only). */
  clipFolders(): Promise<ClipFolder[]>;
  reveal(path: string): Promise<void>;
  openFile(path: string): Promise<void>;
  /** A URL the stage can play a finished video from; null shows still frames. */
  resultUrl(path: string): Promise<string | null>;
  /** Puts a finished video on the clipboard as a file, ready to paste into Discord. */
  copyFile(path: string): Promise<void>;
  /** Renames a finished video, keeping its extension; returns the new path. */
  renameResult(path: string, name: string): Promise<string>;
  /** The window no longer shows this result: Lite lets its file go (memory and disk); the desktop keeps the user's file. */
  forget(path: string): Promise<void>;
  /** A finished video's keyframe times: where a cut can start. Empty for sound only. */
  keyframes(path: string): Promise<number[]>;
  /** Cuts a finished video to `start..end` (seconds into it) without compressing it again.
   *  The start moves back to a keyframe; the uncut file goes to the bin. */
  cutResult(path: string, start: number, end: number): Promise<Cut>;
  /** Asks the release feed for a newer version; null when this one is the latest. */
  checkUpdate(): Promise<UpdateInfo | null>;
  /** Installs the update `checkUpdate` found and restarts the app. Running jobs are stopped. */
  installUpdate(): Promise<void>;
  /** Puts what a bug report needs on the clipboard, as Markdown with the home folder hidden. `log` is the shown job's FFmpeg log. */
  copyDiagnostics(log: string[]): Promise<void>;
  /** Drags a finished video out of the window, a filmstrip thumbnail under the pointer. */
  dragOut(path: string, thumb: string | null): Promise<void>;
  pickVideos(): Promise<string[]>;
  pickFolder(): Promise<string | null>;
  onJob(handler: (event: JobEvent) => void): Promise<() => void>;
  onDrop(handler: (event: DropEvent) => void): Promise<() => void>;
  /** Videos opened with Sub20 ("Open with", Explorer, a file manager) while it is already running. */
  onOpened(handler: (paths: string[]) => void): Promise<() => void>;
  /** A watch notice was clicked; it says what to open. */
  onNotice(handler: (notice: NoticeClick) => void): Promise<() => void>;
  /** The folder watch put new clips on the bench. */
  onBenched(handler: (paths: string[]) => void): Promise<() => void>;
  /** Keeps the bench's unfinished clips for the next launch (desktop only). */
  saveBench?(clips: BenchClip[]): Promise<void>;
}
