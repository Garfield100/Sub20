// A faked shell for `e2e/ipc.spec.mts`: Tauri's own `mockIPC` answers the window's commands, so the
// window runs its real Tauri backend (`src/lib/tauri.ts`) against this file instead of Rust. Served by
// Vite and loaded before `src/main.ts` (the spec puts it in the page), it hands most commands to the
// mock backend and lets a spec hold, fail or reorder the ones it tests. `window.__setup` configures it
// before the page loads; `window.shell` is what a spec reads and drives.
import { mockConvertFileSrc, mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { mockBackend } from "../src/lib/mock";
import type { BenchClip, JobEvent, Trim } from "../src/lib/types";

export interface Setup {
  /** The saved bench `bootstrap` returns. */
  bench?: BenchClip[];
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
const emit = (event: string, payload: unknown) =>
  (window as any).__TAURI_INTERNALS__.invoke("plugin:event|emit", { event, payload });
let nextJob = 1;

async function handle(cmd: string, args: Args = {}): Promise<unknown> {
  calls.push({ cmd, args: structuredClone(args) });
  switch (cmd) {
    case "bootstrap": {
      for (const path of setup.benchedDuringBoot ?? []) await emit("benched", [path]);
      return { ...(await mockBackend.bootstrap()), bench: setup.bench ?? [], openedWith: [] };
    }
    case "ffmpeg_status":
      return mockBackend.ffmpegStatus();
    case "find_videos":
      return mockBackend.findVideos(args.paths);
    case "add_videos": {
      const [path] = args.paths as string[];
      if (setup.holdRestore && setup.bench?.some((clip) => clip.path === path)) await released;
      if (setup.unreadable?.includes(path)) throw `${path} can't be read`;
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
    case "save_bench":
    case "save_settings":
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
(window as any).shell = { calls, emit, release };
