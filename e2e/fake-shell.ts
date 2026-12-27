// A faked shell for `e2e/ipc.spec.mts`: Tauri's own `mockIPC` answers the window's commands, so the
// window runs its real Tauri backend (`src/lib/tauri.ts`) against this file instead of Rust. Served by
// Vite and loaded before `src/main.ts` (the spec puts it in the page), it hands most commands to the
// mock backend and lets a spec hold, fail or reorder the ones it tests. `window.__setup` configures it
// before the page loads; `window.shell` is what a spec reads and drives.
import { mockConvertFileSrc, mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { mockBackend } from "../src/lib/mock";
import type { BenchClip, FfmpegStatus, JobEvent, Trim } from "../src/lib/types";

export interface Setup {
  /** The saved bench `bootstrap` returns. */
  bench?: BenchClip[];
  /** The videos Sub20 was opened with. */
  openedWith?: string[];
  /** What FFmpeg answers each time it is asked; that it runs, when null or past the end. No video asked
   * for while it doesn't run can be read. */
  ffmpeg?: (FfmpegStatus | null)[];
  /** Hold this one of its answers (1 is the first) until `shell.answer()`. */
  holdFfmpeg?: number;
  /** Hold `add_videos` for the saved bench until `shell.release()`. */
  holdRestore?: boolean;
  /** Paths whose `add_videos` throws. */
  unreadable?: string[];
  /** Emitted as `benched` while `bootstrap` runs, before it returns. */
  benchedDuringBoot?: string[];
  /** Emit each job's whole run before `compress` returns its ids. */
  eventsBeforeReply?: boolean;
}

type Args = Record<string, any>;
const setup: Setup = (window as any).__setup ?? {};
const calls: { cmd: string; args: Args }[] = [];
let release = () => {};
const released = new Promise<void>((resolve) => (release = resolve));
let answer = () => {};
const answered = new Promise<void>((resolve) => (answer = resolve));
let asked = 0;
let unusable = false;
const emit = (event: string, payload: unknown) =>
  (window as any).__TAURI_INTERNALS__.invoke("plugin:event|emit", { event, payload });
let nextJob = 1;

async function handle(cmd: string, args: Args = {}): Promise<unknown> {
  calls.push({ cmd, args: structuredClone(args) });
  switch (cmd) {
    case "bootstrap": {
      for (const path of setup.benchedDuringBoot ?? []) await emit("benched", [path]);
      return { ...(await mockBackend.bootstrap()), bench: setup.bench ?? [], openedWith: setup.openedWith ?? [] };
    }
    case "ffmpeg_status": {
      const nth = ++asked;
      if (nth === setup.holdFfmpeg) await answered;
      const status = setup.ffmpeg?.[nth - 1] ?? (await mockBackend.ffmpegStatus());
      unusable = !status.found;
      return status;
    }
    case "find_videos":
      return mockBackend.findVideos(args.paths);
    case "add_videos": {
      const [path] = args.paths as string[];
      const refused = unusable;
      if (setup.holdRestore && setup.bench?.some((clip) => clip.path === path)) await released;
      if (setup.unreadable?.includes(path)) throw `${path} can't be read`;
      // As the shell says it: an answer about the file, not an error.
      if (refused) return [{ path, name: path.split("\\").pop(), info: null, playUrl: null, error: "FFmpeg could not be started." }];
      return mockBackend.addVideos(args.paths);
    }
    case "filmstrip":
      return [];
    case "estimate":
      return mockBackend.estimate(args.info, args.trim, args.options);
    case "encoders":
      return mockBackend.encoders(args.refresh);
    case "compress":
      return compress(args.jobs);
    case "save_settings":
      // The shell uses a chosen folder at once, before it is asked whether that FFmpeg runs.
      if (args.settings.ffmpegFolder) unusable = Boolean(setup.ffmpeg?.[asked]);
      return args.settings;
    case "pick_folder":
      return String.raw`C:\Users\demo\ffmpeg`;
    case "save_bench":
    case "watch_status":
    case "check_update":
      return null;
    case "history_list":
    case "clip_folders":
      return [];
    case "plugin:window|is_maximized":
      return false;
    default:
      // Window plumbing (listeners on resize and drop) and anything a spec doesn't need.
      return null;
  }
}

async function compress(jobs: { path: string; trim: Trim | null }[]): Promise<string[]> {
  const ids = jobs.map(() => `job-${nextJob++}`);
  if (setup.eventsBeforeReply) {
    for (const [index, id] of ids.entries()) {
      const input = jobs[index].path;
      const events: JobEvent[] = [
        { type: "queued", id, input, origin: "manual" },
        { type: "started", id, encoder: "h264_nvenc", hardware: true, videoKbps: 2000, width: 1280, height: 720 },
        { type: "progress", id, phase: "encoding", percent: 50, speed: 3, etaSeconds: 2, outBytes: 5 << 20 },
        { type: "done", id, result: {
          output: input.replace(/\.\w+$/, "-20mb.mp4"), sizeBytes: 19 << 20, originalBytes: 248 << 20, duration: 41, shortOf: null, stopped: null, width: 1280,
          height: 720, videoKbps: 2000, audioKbps: 128, encoder: "h264_nvenc", hardware: true, fellBackFrom: null, attempts: 1,
          elapsedSeconds: 4, targetMb: 20, replacedOriginal: false,
        } },
      ];
      for (const event of events) await emit("job", event);
    }
  }
  return ids;
}

mockWindows("main");
mockConvertFileSrc("windows");
mockIPC(handle, { shouldMockEvents: true });
(window as any).shell = { calls, emit, release, answer };
