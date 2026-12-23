// Sub20 Lite's own encode, from a dropped file to the result: clips FFmpeg makes, compressed by
// `web/backend.ts` in the browser, and read back with FFprobe. What Mediabunny is relied on for is
// here, so an update to it is checked by running this.
import { after, before, describe, test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import type { Page } from "playwright-core";
import { open, start, stop } from "./harness.mts";

const MB = 1024 * 1024;
const wasm = existsSync(new URL("../src/lib/web/plan.wasm", import.meta.url));
const tools = ["ffmpeg", "ffprobe"].every((tool) => spawnSync(tool, ["-version"]).status === 0);
// CI installs both, so there a missing one is a fault, not a reason to skip.
const skip = process.env.CI ? false
  : !wasm ? "plan.wasm isn't built (node scripts/build-plan-wasm.mjs)" : !tools && "FFmpeg isn't installed";

let page: Page;
let errors: string[];
let folder: string;
let encodes = false;

before(async () => {
  if (skip) return;
  folder = mkdtempSync(join(tmpdir(), "sub20-lite-"));
  await start();
  ({ page, errors } = await open("lite-lab.html"));
  encodes = await page.evaluate(async () => (await (await import(/* @vite-ignore */ "/src/lib/web/gpu.ts" as string)).codecsHere()).length > 0);
}, { timeout: 120_000 });

after(async () => {
  if (skip) return;
  await stop();
  rmSync(folder, { recursive: true, force: true });
});

/** A test that needs a browser that encodes video. */
const lite = (name: string, run: () => Promise<void>) => test(name, { skip, timeout: 60_000 }, async (t) => {
  if (!encodes) return t.skip("this browser encodes no video");
  await run();
  assert.deepEqual(errors, []);
});

/** Makes a clip in the test's folder with FFmpeg. */
function make(name: string, ...args: string[]): string {
  const path = join(folder, name);
  execFileSync("ffmpeg", ["-y", "-loglevel", "error", ...args, path]);
  return path;
}

const lavfi = (graph: string) => ["-f", "lavfi", "-i", graph];
const H264 = ["-c:v", "libx264", "-preset", "ultrafast", "-pix_fmt", "yuv420p"];

/** Drops a clip on Lite and compresses it, whole or trimmed. The result is saved beside it. `stills` are times to
 * look at in the clip, the way the stage does for one the browser can't play. */
async function compress(clip: string, { mb = 1, trim = null as [number, number] | null, stills = [] as number[] } = {}) {
  await page.setInputFiles("#files", clip);
  const made = await page.evaluate(async ({ mb, trim, stills }) => {
    const load = (path: string) => import(/* @vite-ignore */ `/src/lib/web/${path}.ts`);
    const { webBackend } = await load("backend") as { webBackend: import("../src/lib/types").Backend };
    const { settingsFrom } = await load("settings") as typeof import("../src/lib/web/settings");
    const data = new DataTransfer();
    data.items.add((document.getElementById("files") as HTMLInputElement).files![0]);
    let path = "";
    const undrop = await webBackend.onDrop((event) => { if (event.type === "drop") [path] = event.paths; });
    window.dispatchEvent(new DragEvent("drop", { dataTransfer: data }));
    undrop();
    const [{ info, error }] = await webBackend.addVideos([path]);
    if (!info) throw new Error(error!);
    const seen: string[] = [];
    for (const at of stills) {
      const dot = new OffscreenCanvas(1, 1).getContext("2d")!;
      dot.drawImage(await createImageBitmap(await (await fetch(await webBackend.previewFrame(path, at))).blob()), 0, 0, 1, 1);
      const [red, , blue] = dot.getImageData(0, 0, 1, 1).data;
      seen.push(red > blue ? "red" : "blue");
    }
    let finish: (event: import("../src/lib/types").JobEvent) => void;
    const ended = new Promise<import("../src/lib/types").JobEvent>((resolve) => (finish = resolve));
    const unlisten = await webBackend.onJob((event) => { if (["done", "failed", "canceled"].includes(event.type)) finish(event); });
    const options = { ...settingsFrom(null).profiles[0].options, targetMb: mb };
    await webBackend.compress([{ path, trim: trim && { start: trim[0], end: trim[1] }, options, outputName: null }]);
    const event = await ended;
    unlisten();
    if (event.type !== "done") throw new Error(event.type === "failed" ? event.error : event.type);
    const { output } = event.result;
    const bytes = new Uint8Array(await (await fetch((await webBackend.resultUrl(output))!)).arrayBuffer());
    await webBackend.forget(output);
    let text = "";
    for (let i = 0; i < bytes.length; i += 32768) text += String.fromCharCode(...bytes.subarray(i, i + 32768));
    return { info, seen, base64: btoa(text) };
  }, { mb, trim, stills });
  const path = join(folder, `result-${trim ? "trimmed" : "whole"}-${basename(clip)}.mp4`);
  writeFileSync(path, Buffer.from(made.base64, "base64"));
  return { path, info: made.info, seen: made.seen, bytes: readFileSync(path), ...facts(path) };
}

interface Stream { codec_type: string; duration: string; start_time: string; channels?: number; tags?: object }

/** What FFprobe says of a file. */
function facts(path: string) {
  const { streams, format } = JSON.parse(execFileSync("ffprobe", ["-v", "error", "-show_streams", "-show_format", "-of", "json", path], { encoding: "utf8" }));
  return {
    /** Every tag on the file and its tracks. */
    said: JSON.stringify([format.tags, ...(streams as Stream[]).map((s) => s.tags)]),
    picture: (streams as Stream[]).find((s) => s.codec_type === "video")!,
    sound: (streams as Stream[]).filter((s) => s.codec_type === "audio"),
    duration: Number(format.duration),
  };
}

const near = (value: number, wanted: number, by: number, what: string) =>
  assert.ok(Math.abs(value - wanted) <= by, `${what}: ${value} should be ${wanted}`);

/** When the one sound in a file begins and ends, in seconds. */
function heard(path: string): [number, number] {
  const { stderr } = spawnSync("ffmpeg", ["-hide_banner", "-i", path, "-map", "0:a", "-af", "aresample=async=1:first_pts=0,silencedetect=n=-40dB:d=0.3", "-f", "null", "-"], { encoding: "utf8" });
  const times = (label: string) => [...stderr.matchAll(new RegExp(`${label}: ([\\d.-]+)`, "g"))].map((m) => Number(m[1]));
  const [starts, ends] = [times("silence_start"), times("silence_end")];
  assert.ok(starts.length === 2 && ends.length, `one sound in the middle: ${starts}; ${ends}`);
  return [ends[0], starts[1]];
}

/** "red" or "blue": the picture at `at` seconds. */
function colour(path: string, at: number): string {
  const [red, , blue] = execFileSync("ffmpeg", ["-loglevel", "error", "-ss", String(at), "-i", path, "-frames:v", "1", "-vf", "scale=1:1", "-pix_fmt", "rgb24", "-f", "rawvideo", "-"]);
  return red > blue ? "red" : "blue";
}

describe("Lite's encode", () => {
  lite("lands under the limit, as long as was asked for", async () => {
    // Noisy enough for a graphics card to need a second try, not so much that the encoder CI has can never fit it (at 20 it misses by 3%).
    const clip = make("busy.mp4", ...lavfi("testsrc2=s=640x360:r=30:d=8,noise=alls=8:allf=t"), ...lavfi("sine=440:d=8"), ...H264, "-crf", "10", "-c:a", "aac");
    assert.ok(readFileSync(clip).length > 2 * MB, "the clip has to be over the limit");
    for (const [trim, length] of [[null, 8], [[2, 5], 3]] as const) {
      const made = await compress(clip, { trim: trim && [...trim] });
      assert.ok(made.bytes.length <= MB, `${made.bytes.length} bytes is over 1 MB`);
      near(made.duration, length, 0.1, "the result's length");
      near(Number(made.picture.duration), length, 0.1, "the picture's length");
      near(Number(made.sound[0].duration), length, 0.1, "the sound's length");
    }
  });

  // One sound track goes through Mediabunny's own path, two through ours.
  for (const kind of ["mp4", "mkv"]) for (const tracks of [1, 2]) {
    lite(`carries nothing the source says about itself (${kind}, ${tracks === 1 ? "one sound track" : "two"})`, async () => {
      const sounds = Array.from({ length: tracks }, () => ["-map", "1"]).flat();
      const names = ["title", "handler_name"].flatMap((tag) => ["v", ...Array.from({ length: tracks }, (_, i) => `a:${i}`)].flatMap((s) => [`-metadata:s:${s}`, `${tag}=Secret track`]));
      const clip = make(`tagged${tracks}.${kind}`, ...lavfi("testsrc2=s=320x180:r=30:d=1"), ...lavfi("sine=440:d=1"), "-map", "0", ...sounds, ...H264, "-c:a", "aac",
        "-metadata", "title=Secret title", "-metadata", "artist=Secret artist", "-metadata", "location=+51.5007-000.1246/", ...names, "-metadata:s", "language=fra");
      for (const said of ["Secret title", "Secret artist", "Secret track", "51.5007", '"fr']) assert.ok(facts(clip).said.includes(said), `the clip should say ${said}`);
      const made = await compress(clip);
      for (const said of ["Secret", "51.5007", '"fr']) assert.ok(!made.said.includes(said) && !made.bytes.includes(said), `the result says ${said}`);
      // The clip's sound is mono and a mix is stereo: one track with no hole isn't mixed.
      assert.equal(made.sound[0].channels, tracks);
    });
  }

  lite("leaves out a sound track the browser can't read, and keeps the other", async () => {
    const clip = make("unreadable.mov", ...lavfi("testsrc2=s=320x180:r=30:d=2"), ...lavfi("sine=440:d=2"), ...lavfi("sine=880:d=2"), "-map", "0", "-map", "1", "-map", "2", ...H264, "-c:a", "aac");
    // Each track's sound description, renamed from AAC to a format of Apple's nothing here decodes.
    const bytes = readFileSync(clip);
    const entries: number[] = [];
    for (let at = bytes.indexOf("moov"); (at = bytes.indexOf("mp4a", at + 4)) >= 0;) if (bytes.readUInt32BE(at - 8) === 1) entries.push(at);
    assert.equal(entries.length, 2);
    const rename = (entry: number) => {
      bytes.write("dapa", bytes.indexOf("esds", entry), "latin1");
      bytes.write("apac", entry, "latin1");
      writeFileSync(clip, bytes);
    };
    // The first is the one Mediabunny would pick by itself.
    rename(entries[0]);
    const one = await compress(clip);
    assert.deepEqual([one.info.unreadableAudio, one.info.audioTracks], [[0], 1]);
    assert.equal(one.sound.length, 1);
    near(Number(one.sound[0].duration), 2, 0.1, "the sound's length");
    rename(entries[1]);
    const none = await compress(clip);
    assert.deepEqual([none.info.unreadableAudio, none.info.hasAudio, none.sound.length], [[0, 1], false, 0]);
    near(none.duration, 2, 0.1, "the silent result's length");
  });

  // Each has one beep, from 5 to 6 s.
  const picture = lavfi("testsrc2=s=320x180:r=30:d=8");
  const beep = (length: number, at: number) => lavfi(`sine=1000:d=${length},volume=0:enable='not(between(t,${at},${at + 1}))'`);
  const both = ["-map", "0", "-map", "1", "-map", "2", ...H264, "-c:a", "aac"];
  const holed = (name: string, sound: string) => {
    const whole = make("whole.mkv", ...picture, ...lavfi("anullsrc=d=8"), ...beep(8, 5), ...both);
    return make(name, "-i", whole, "-map", "0:v", "-map", sound, "-c", "copy", "-bsf:a", "noise=drop='between(pts*tb,2,4)'");
  };
  const beeps: [string, () => string][] = [
    ["a second track that starts 2 s in", () => make("late.mp4", ...picture, ...lavfi("anullsrc=d=8"), "-itsoffset", "2", ...beep(6, 3), ...both)],
    ["two tracks with a 2 s hole", () => holed("holes.mkv", "0:a")],
    ["a second track that outlasts the first", () => make("early.mp4", ...picture, ...lavfi("anullsrc=d=3"), ...beep(8, 5), ...both)],
    ["one track with a 2 s hole (mkv)", () => holed("alone.mkv", "0:a:1")],
    ["one track with a 2 s hole (mp4)", () => holed("alone.mp4", "0:a:1")],
  ];
  for (const [name, clip] of beeps) {
    lite(`plays ${name} at its time, whole and trimmed`, async () => {
      const path = clip();
      for (const [trim, at] of [[null, 5], [[1, 7], 4]] as const) {
        const [from, to] = heard((await compress(path, { trim: trim && [...trim] })).path);
        near(from, at, 0.1, "the beep's start");
        near(to, at + 1, 0.1, "the beep's end");
      }
    });
  }

  lite("gives an HDR clip its colour back", async () => {
    const clip = make("hdr.mp4", ...lavfi("testsrc2=s=320x180:r=30:d=1"),
      "-vf", "zscale=tin=bt709:t=smpte2084:pin=bt709:p=bt2020:min=bt709:m=bt2020nc:rin=tv:r=tv:npl=100,format=yuv420p10le",
      "-c:v", "libvpx-vp9", "-deadline", "realtime", "-cpu-used", "8", "-color_primaries", "bt2020", "-color_trc", "smpte2084", "-colorspace", "bt2020nc");
    const saturation = (path: string) => {
      const out = execFileSync("ffmpeg", ["-loglevel", "error", "-i", path, "-vf", "format=yuv420p,signalstats,metadata=print:key=lavfi.signalstats.SATAVG:file=-", "-f", "null", "-"], { encoding: "utf8" });
      const values = [...out.matchAll(/SATAVG=([\d.]+)/g)].map((m) => Number(m[1]));
      return values.reduce((sum, value) => sum + value, 0) / values.length;
    };
    const made = await compress(clip);
    assert.equal(made.info.hdr, "pq");
    const [grey, result] = [saturation(clip), saturation(made.path)];
    assert.ok(result > grey * 2, `saturation ${result.toFixed(0)}, untreated ${grey.toFixed(0)}`);
  });

  // Red for 2 s, then blue for 4.
  const redThenBlue = [...lavfi("color=red:s=320x180:r=30:d=2"), ...lavfi("color=blue:s=320x180:r=30:d=4"), ...lavfi("sine=440:d=6"),
    "-filter_complex", "[0][1]concat=n=2:v=1[v]", "-map", "[v]", "-map", "2", ...H264, "-c:a", "aac"];

  lite("counts an MPEG-TS clip from its first picture, wherever its own clock starts", async () => {
    const clip = make("stream.ts", ...redThenBlue, "-output_ts_offset", "5000");
    const made = await compress(clip, { trim: [1.5, 4.5], stills: [0, 1.9, 2.1] });
    assert.deepEqual(made.seen, ["red", "red", "blue"], "the stage's still frames");
    near(made.info.duration, 6, 0.1, "the clip's length");
    near(made.duration, 3, 0.1, "the result's length");
    near(Number(made.picture.start_time), 0, 0.05, "the picture's start");
    assert.deepEqual([0, 0.3, 0.7].map((at) => colour(made.path, at)), ["red", "red", "blue"]);
    near((await compress(clip)).duration, 6, 0.1, "the whole result's length");
    // This one begins 4 s before the clock starts over, after 26.5 hours.
    const late = await compress(make("late.ts", ...redThenBlue, "-output_ts_offset", "95440"));
    near(late.info.duration, 6, 0.1, "the clip's length");
    near(Number(late.picture.duration), 6, 0.1, "the picture's length");
  });

  lite("counts other clips on the clock a browser plays them on", async () => {
    // Its first picture is at 1.4 s, and a player shows blue from 3.4 s.
    const made = await compress(make("offset.mkv", ...redThenBlue, "-output_ts_offset", "1.4"), { trim: [2, 5] });
    assert.deepEqual([1.2, 1.6].map((at) => colour(made.path, at)), ["red", "blue"]);
  });
});
