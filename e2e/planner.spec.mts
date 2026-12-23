// The mock's planner (src/lib/mock.ts) against the real one (plan.rs, as WebAssembly through
// planner.ts), over a grid of sources, sizes, codecs, sound and trims, in the page. The mock
// drives design work, so it must say what the app would: the size, the sound and the verdict.
import { after, before, test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readdirSync, statSync } from "node:fs";
import { open, start, stop } from "./harness.mts";

before(start, { timeout: 120_000 });
after(stop);

const built = new URL("../src/lib/web/plan.wasm", import.meta.url);
const wasm = existsSync(built);

/** Said with a failure: git ignores plan.wasm, so a local one can be older than the planner it is made from. */
function older() {
  const made = statSync(built).mtimeMs;
  const sources = ["../crates/core/src/", "../crates/plan-wasm/src/"].map((folder) => new URL(folder, import.meta.url));
  const newer = sources.some((folder) => readdirSync(folder).some((file) => statSync(new URL(file, folder)).mtimeMs > made));
  return newer ? "plan.wasm is older than the engine's source: run node scripts/build-plan-wasm.mjs, then this again. " : "";
}

test("the mock plans as the Rust planner does", { skip: !wasm && "plan.wasm isn't built (node scripts/build-plan-wasm.mjs)" }, async () => {
  const { page, errors } = await open();
  const result = await page.evaluate(async () => {
    // Vite serves these by URL; the casts give them their types.
    const [mockUrl, plannerUrl] = ["/src/lib/mock.ts", "/src/lib/web/planner.ts"];
    const { planFor, DEFAULT_OPTIONS } = (await import(mockUrl)) as typeof import("../src/lib/mock.ts");
    const { loadPlanner } = (await import(plannerUrl)) as typeof import("../src/lib/web/planner.ts");
    const rust = await loadPlanner();

    const source = (width: number, height: number, duration: number, fps: number, mb: number, codec: string, audioKbps = 160) => ({
      duration, sizeBytes: Math.round(mb * 1048576), hasVideo: true, hasAudio: true, width, height, displayWidth: width,
      displayHeight: height, rotation: 0, fps, videoCodec: codec, pixelFormat: "yuv420p",
      videoKbps: (mb * 8192) / duration - audioKbps, audioCodec: "aac", audioKbps, audioChannels: 2, audioTracks: 1, unreadableAudio: [], hdr: null,
    });
    const SOURCES = [
      source(3840, 2160, 72.4, 60, 612, "hevc"),
      source(2560, 1440, 41, 60, 248, "h264"),
      source(1920, 1080, 1840, 30, 1320, "h264"),
      source(1920, 1080, 12, 30, 40, "h264"),
      source(1080, 1920, 18.6, 30, 46.2, "h264"),
      source(1280, 720, 300, 24, 180, "h264", 96),
      source(854, 480, 95, 30, 30, "h264", 64),
      { ...source(1920, 1080, 30, 60, 60, "hevc"), hasAudio: false, audioTracks: 0, unreadableAudio: [0] },
    ];
    const SIZES = [8, 10, 20, 50, 500];
    const CODECS = ["h264", "hevc", "av1"] as const;
    const SOUND = [
      { audio: "aac", container: "mp4", audioKbps: 128 },
      { audio: "opus", container: "mkv", audioKbps: 128 },
      { audio: "opus", container: "mp4", audioKbps: 96 },
      { audio: "none", container: "mp4", audioKbps: 128 },
    ] as const;
    // The other choices Options offers: a frame-rate cap, a fixed picture size, a fixed bitrate.
    const CHOICES = [{}, { maxFps: 30 }, { autoResolution: false, maxShortSide: 720 }, { videoKbps: 2500 }, { videoKbps: 2500, maxFps: 30 }];
    // Whole, the first 5 s, a middle part, a trim within 0.02 s of the ends (no trim), one past the end.
    const TRIMS = (d: number) => [
      null, { start: 0, end: 5 }, { start: d / 3, end: (d * 2) / 3 }, { start: 0.01, end: d - 0.01 }, { start: d / 2, end: d + 5 },
    ];
    // What the window shows of a plan and what the job is given; the mock leaves out notes and the expected size.
    const SHOWN = ["start", "duration", "trimmed", "targetBytes", "videoKbps", "audio", "audioKbps", "width", "height", "scaled", "fpsCap", "quality"] as const;
    const outcome = (plan: () => Record<string, unknown>) => {
      try {
        const p = plan();
        return Object.fromEntries(SHOWN.map((key) => [key, p[key]]));
      } catch (error) {
        return { refused: error instanceof Error ? error.message : String(error) };
      }
    };

    // No encoder named, then the headroom a graphics card gets and the CPU's.
    const ENCODERS = { h264: [null, "h264_nvenc", "libx264"], hevc: [null, "hevc_nvenc", "libx265"], av1: [null, "av1_nvenc", "libsvtav1"] };

    let cases = 0;
    let capped = 0;
    for (const info of SOURCES)
      for (const targetMb of SIZES)
        for (const codec of CODECS)
          for (const sound of SOUND)
            for (const choice of CHOICES)
              for (const trim of TRIMS(info.duration)) {
                let whole: unknown;
                for (const encoder of ENCODERS[codec]) {
                  const options = { ...DEFAULT_OPTIONS, targetMb, codec, ...sound, ...choice };
                  const mock = outcome(() => planFor(info, trim, options, encoder) as unknown as Record<string, unknown>);
                  const real = outcome(() => rust.plan(info, trim, options, null, encoder) as unknown as Record<string, unknown>);
                  cases++;
                  if (JSON.stringify(mock) !== JSON.stringify(real))
                    return { cases, capped, first: { info, targetMb, codec, sound, choice, trim, encoder, mock, real } };
                  if (!encoder) whole = real.videoKbps;
                  else if (real.videoKbps !== whole) capped++;
                }
              }
    return { cases, capped, first: null };
  });
  assert.equal(result.first, null, `${older()}the planners disagree (case ${result.cases}): ${JSON.stringify(result.first, null, 2)}`);
  assert.ok(result.cases >= 972, `only ${result.cases} cases`);
  assert.ok(result.capped >= 500, `only ${result.capped} capped`);
  assert.deepEqual(errors, []);
  await page.close();
});
