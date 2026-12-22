// Cuts the demo from what capture.mts recorded, then compresses each cut with Sub20 itself.
//
//   node scripts/demo/cut.mts CAP OUT [--layouts wide,narrow]
//
// For each layout: the frames are composed here (sharp, from the site's dependencies) at the cut's
// size, written losslessly through FFmpeg, then compressed by `cargo run --example compress` to
// OUT/demo-<layout>.mp4 (site/src/assets/demo/): the whole window, then a cross-fade into the chat
// (the owner's pick of three, P4-T5). It loops: it ends by fading into its first frame, which is the
// poster (window.webp). readme.mts makes the README's GIFs from the same composed frames.
import { spawn, spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, renameSync, statSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import type { Layout, Recording } from "./capture.mts";
import { FPS } from "./capture.mts";

const root = resolve(import.meta.dirname, "../..");
export const sharp = createRequire(join(root, "site/package.json"))("sharp") as typeof import("sharp");

/** The cut's size, and what Sub20 is asked for: the short side kept, and the size it must fit. */
const OUTPUT: Record<"wide" | "narrow", { width: number; height: number; mb: number }> = {
  wide: { width: 1920, height: 720, mb: 1.2 },
  narrow: { width: 700, height: 750, mb: 0.7 },
};

/** A stretch of the window's recording, played at `speed`. */
interface Segment { from: number; to: number; speed: number }

const ease = (t: number) => (t < 0.5 ? 4 * t * t * t : 1 - (-2 * t + 2) ** 3 / 2);

/** The frame shown at `t` seconds of a recording: the last one taken at or before it. */
function frameAt(rec: Recording, t: number): string {
  let lo = 0, hi = rec.frames.length - 1;
  while (lo < hi) {
    const mid = (lo + hi + 1) >> 1;
    if (rec.frames[mid].t <= t) lo = mid; else hi = mid - 1;
  }
  return rec.frames[lo].file;
}

/** The story's stretches: the drags at their own pace, the wait for the encode quicker. */
function segments(b: Record<string, number>): Segment[] {
  return [
    { from: b.hold - 1.0, to: b.compress + 0.3, speed: 1 },
    { from: b.compress + 0.3, to: b.done, speed: 2.6 },
    { from: b.done, to: b.filled, speed: 1.6 },
    { from: b.filled, to: b.end, speed: 1 },
  ];
}

/** Output seconds to recording seconds through the segments. */
function timeline(segs: Segment[]) {
  const starts: number[] = [];
  let total = 0;
  for (const s of segs) {
    starts.push(total);
    total += (s.to - s.from) / s.speed;
  }
  const source = (t: number) => {
    let i = segs.length - 1;
    while (i > 0 && t < starts[i]) i--;
    const s = segs[i];
    return Math.min(s.to, s.from + (t - starts[i]) * s.speed);
  };
  return { total, source };
}

/** A frame at the output size, as raw RGB. */
async function view(file: string, ow: number, oh: number): Promise<Buffer> {
  return sharp(file).resize(ow, oh, { fit: "fill", kernel: "lanczos3" }).removeAlpha().raw().toBuffer();
}

/** `a` and `b` (raw RGB of one size) mixed, `k` of the way to `b`. */
function mix(a: Buffer, b: Buffer, k: number): Buffer {
  if (k <= 0) return a;
  if (k >= 1) return b;
  const out = Buffer.allocUnsafe(a.length);
  for (let i = 0; i < a.length; i++) out[i] = a[i] + (b[i] - a[i]) * k;
  return out;
}

/** The whole story and its chat beat at `ow`x`oh`, lossless; returns the file and its length in seconds. */
export async function compose(cap: string, outDir: string, layout: Layout, ow: number, oh: number): Promise<{ lossless: string; total: number }> {
  const dir = join(cap, layout);
  const rec: Recording = JSON.parse(readFileSync(join(dir, "window.json"), "utf8"));
  const chatRec: Recording = JSON.parse(readFileSync(join(dir, "chat.json"), "utf8"));
  const segs = segments(rec.beats);
  const line = timeline(segs);
  // After the window: into the chat (a short cross-fade), its message arriving, then a fade into frame one.
  const into = 0.45;
  const chatFrom = chatRec.beats.arrive - 0.35;
  const chatHold = 2.3;
  const back = 0.6;
  const windowEnd = line.total;
  const total = windowEnd + chatHold + back;
  const frames = Math.round(total * FPS);
  const first = await view(rec.frames[0].file, ow, oh);

  mkdirSync(outDir, { recursive: true });
  const lossless = join(outDir, `demo-${layout}.mkv`);
  const ffmpeg = spawn("ffmpeg", ["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", `${ow}x${oh}`, "-r", String(FPS), "-i", "-",
    "-c:v", "ffv1", "-pix_fmt", "yuv444p", lossless], { stdio: ["pipe", "inherit", "inherit"] });
  const done = new Promise<void>((ok, fail) => ffmpeg.on("close", (code) => (code === 0 ? ok() : fail(new Error(`ffmpeg exited ${code}`)))));
  const write = (b: Buffer) => new Promise<void>((ok) => (ffmpeg.stdin.write(b) ? ok() : ffmpeg.stdin.once("drain", ok)));

  const lastWindow = await view(frameAt(rec, segs.at(-1)!.to), ow, oh);
  try {
  for (let i = 0; i < frames; i++) {
    const t = i / FPS;
    let frame: Buffer;
    if (t < windowEnd) {
      frame = await view(frameAt(rec, line.source(t)), ow, oh);
    } else {
      const c = t - windowEnd;
      const chat = await view(frameAt(chatRec, chatFrom + Math.min(c, chatHold)), ow, oh);
      frame = c < into ? mix(lastWindow, chat, ease(c / into)) : chat;
      if (c > chatHold) frame = mix(frame, first, ease((c - chatHold) / back));
    }
    await write(frame);
  }
  } catch (error) {
    ffmpeg.kill();
    throw error;
  }
  ffmpeg.stdin.end();
  await done;
  return { lossless, total };
}

async function cut(cap: string, outDir: string, layout: keyof typeof OUTPUT): Promise<string> {
  const { width: ow, height: oh } = OUTPUT[layout];
  const { lossless, total } = await compose(cap, outDir, layout, ow, oh);
  // Compressed by Sub20 itself: the engine's example, at the cut's own size, aimed at the size it must fit.
  const short = Math.min(ow, oh);
  const run = spawnSync("node", ["scripts/cargo.mjs", "run", "-q", "--release", "-p", "sub20-core", "--example", "compress", "--",
    "--mb", String(OUTPUT[layout].mb), "--short-side", String(short), "--out", outDir, "--json", lossless], { cwd: root, encoding: "utf8" });
  const line1 = run.stdout.trim().split("\n").filter((l) => l.startsWith("{")).at(-1);
  if (run.status !== 0 || !line1) throw new Error(`compress failed: ${run.stderr}${run.stdout}`);
  const report = JSON.parse(line1);
  if (report.error) throw new Error(`compress failed: ${report.error}`);
  const final = join(outDir, `demo-${layout}.mp4`);
  renameSync(report.result.output, final);
  console.log(`${layout}: ${total.toFixed(1)} s, ${(statSync(final).size / 1024).toFixed(0)} KiB, ${report.result.width}x${report.result.height}, ${report.result.encoder}`);
  return final;
}

if (import.meta.main) {
  const [cap, out, ...rest] = process.argv.slice(2);
  if (!cap || !out) throw new Error("usage: node scripts/demo/cut.mts CAP OUT [--layouts wide,narrow]");
  const i = rest.indexOf("--layouts");
  const layouts = (i >= 0 ? rest[i + 1] : "wide,narrow").split(",") as (keyof typeof OUTPUT)[];
  for (const layout of layouts) await cut(cap, out, layout);
}
