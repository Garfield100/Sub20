// Lite's retry loop and GPU step-down (`attempts.ts`), with a fake encoder
// that returns sizes. The planner is a stub with the wasm planner's contract
// (`planner.ts`): `lowerBitrate` answers from a script and records what it
// was asked, so these tests check the loop, not the rule (`plan.rs` tests
// that), and `sizeRetries: 2` mirrors `SIZE_RETRIES`.

import assert from "node:assert/strict";
import { describe, it } from "node:test";
import type { MediaInfo, Plan } from "../types";
import { ConstantQualityMiss, onTheGpu, placeOnGpu, refuseOver, tryToFit, type Made } from "./attempts.ts";

const TARGET = 1000;
const DURATION = 10;

/** A fake encoder: each attempt returns the next size, and the test sees what was encoded and dropped. */
function encoder(sizes: number[]) {
  const encoded: number[] = [];
  const quantizers: (number | undefined)[] = [];
  const dropped: number[] = [];
  const files: Made[] = [];
  const encode = async (attempt: number, videoKbps: number, quantizer?: number) => {
    assert.equal(attempt, encoded.length, "attempts count from 0");
    encoded.push(videoKbps);
    quantizers.push(quantizer);
    if (attempt >= sizes.length) throw new Error("not scripted");
    const file: Made = { blob: { size: sizes[attempt] }, drop: async () => void dropped.push(attempt) };
    files.push(file);
    return file;
  };
  return { encode, encoded, quantizers, dropped, files };
}

/** The planner's retry rule, scripted: each call answers the next of `answers`. */
function planner(answers: number[]) {
  const asked: [number, number, number, number][] = [];
  return {
    asked,
    sizeRetries: 2,
    lowerBitrate(videoKbps: number, size: number, target: number, duration: number) {
      asked.push([videoKbps, size, target, duration]);
      return answers[asked.length - 1];
    },
  };
}

function run(sizes: number[], answers: number[] = [800, 600], target = TARGET, quantizer?: number) {
  const fake = encoder(sizes);
  const rule = planner(answers);
  const retries: [number, number, number][] = [];
  const tried = tryToFit({
    videoKbps: 1000,
    quantizer,
    target,
    duration: DURATION,
    planner: rule,
    encode: fake.encode,
    onRetry: (attempt, overPercent, videoKbps) => retries.push([attempt, overPercent, videoKbps]),
  });
  return { tried, fake, rule, retries };
}

describe("tryToFit", () => {
  it("keeps a first attempt that fits and asks for no retry", async () => {
    const { tried, fake, rule, retries } = run([900]);
    const result = await tried;
    assert.equal(result.under, true);
    assert.equal(result.made, fake.files[0]);
    assert.deepEqual(fake.encoded, [1000]);
    assert.deepEqual(result.attempts.map((a) => [a.videoKbps, a.bytes]), [[1000, 900]]);
    assert.deepEqual([rule.asked, retries, fake.dropped, result.notes], [[], [], [], []]);
  });

  it("keeps a constant-quality attempt that fits", async () => {
    const { tried, fake, rule, retries } = run([900], [], TARGET, 23);
    const result = await tried;
    assert.equal(result.under, true);
    assert.deepEqual(fake.quantizers, [23]);
    assert.deepEqual(result.attempts.map((a) => a.quantizer), [23]);
    assert.deepEqual([rule.asked, retries, fake.dropped, result.notes], [[], [], [], []]);
  });

  it("gives normal retries their full budget after a constant-quality miss", async () => {
    const { tried, fake, rule, retries } = run([2000, 1200, 1100, 900], [800, 600], TARGET, 23);
    const result = await tried;
    assert.equal(result.under, true);
    assert.deepEqual(fake.quantizers, [23, undefined, undefined, undefined]);
    assert.deepEqual(fake.encoded, [1000, 1000, 800, 600]);
    assert.deepEqual(rule.asked, [[1000, 1200, TARGET, DURATION], [800, 1100, TARGET, DURATION]]);
    assert.deepEqual(retries.map(([attempt, , kbps]) => [attempt, kbps]), [[1, 1000], [2, 800], [3, 600]]);
    assert.deepEqual(fake.dropped, [0, 1, 2]);
    assert.equal(result.attempts.length, 4);
    assert.match(result.notes[0], /Constant-quality result/);
  });

  it("records a canceled constant-quality miss and keeps the full normal budget", async () => {
    const fake = encoder([1250, 1200, 1100, 900]);
    const rule = planner([800, 600]);
    const retries: [number, number, number][] = [];
    const tried = tryToFit({
      videoKbps: 1000,
      quantizer: 23,
      target: TARGET,
      duration: DURATION,
      planner: rule,
      encode: async (attempt, videoKbps, quantizer) => {
        const file = await fake.encode(attempt, videoKbps, quantizer);
        if (attempt === 0) {
          // The real encoder removes its partial output before throwing.
          await file.drop();
          throw new ConstantQualityMiss(file.blob.size);
        }
        return file;
      },
      onRetry: (attempt, overPercent, videoKbps) => retries.push([attempt, overPercent, videoKbps]),
    });
    const result = await tried;
    assert.equal(result.under, true);
    assert.deepEqual(fake.quantizers, [23, undefined, undefined, undefined]);
    assert.deepEqual(fake.encoded, [1000, 1000, 800, 600]);
    assert.deepEqual(result.attempts.map((a) => [a.bytes, a.quantizer]), [[1250, 23], [1200, undefined], [1100, undefined], [900, undefined]]);
    assert.deepEqual(retries.map(([attempt, over, kbps]) => [attempt, Math.round(over), kbps]), [[1, 25, 1000], [2, 20, 800], [3, 10, 600]]);
    assert.deepEqual(rule.asked, [[1000, 1200, TARGET, DURATION], [800, 1100, TARGET, DURATION]]);
    assert.deepEqual(fake.dropped, [0, 1, 2]);
    assert.match(result.notes[0], /Constant-quality result was 25\.0% over the limit/);
  });

  it("counts the limit itself as under, and one byte over as over", async () => {
    assert.equal((await run([TARGET]).tried).under, true);
    const over = run([TARGET + 1, 900]);
    const result = await over.tried;
    assert.equal(result.attempts.length, 2);
    assert.deepEqual(over.fake.dropped, [0]);
  });

  it("retries at the planner's bitrate and never keeps the attempt that was over", async () => {
    const { tried, fake, rule, retries } = run([1200, 950]);
    const result = await tried;
    assert.equal(result.under, true);
    assert.deepEqual(rule.asked, [[1000, 1200, TARGET, DURATION]]);
    assert.deepEqual(fake.encoded, [1000, 800], "the planner's answer is the next encode's bitrate");
    assert.deepEqual(retries.map(([attempt, over, kbps]) => [attempt, Math.round(over), kbps]), [[1, 20, 800]]);
    assert.deepEqual(fake.dropped, [0], "the over attempt dropped once, the kept one not");
    assert.equal(result.made, fake.files[1]);
  });

  it("tries SIZE_RETRIES more times, then hands the last over back as over", async () => {
    const { tried, fake, rule, retries } = run([2000, 1500, 1100]);
    const result = await tried;
    assert.equal(result.under, false, "never reported under");
    assert.equal(result.attempts.length, rule.sizeRetries + 1);
    assert.deepEqual(fake.encoded, [1000, 800, 600]);
    // Each retry lowers from the last attempt's bitrate; not asked after the last try.
    assert.deepEqual(rule.asked, [[1000, 2000, TARGET, DURATION], [800, 1500, TARGET, DURATION]]);
    assert.deepEqual(retries.map(([attempt, , kbps]) => [attempt, kbps]), [[1, 800], [2, 600]]);
    assert.deepEqual(fake.dropped, [0, 1], "the last is the caller's to drop");
    assert.equal(result.made, fake.files[2]);
  });

  it("stops when a retry shrinks the file by less than 5%", async () => {
    const { tried, fake, rule } = run([2000, 1901]);
    const result = await tried;
    assert.equal(result.under, false);
    assert.deepEqual(fake.encoded, [1000, 800]);
    assert.equal(rule.asked.length, 1);
    assert.deepEqual(result.notes, ["The encoder won't go below 2 kbps here."]);
    // Exactly 5% smaller is not at the floor: it tries again.
    const shrank = run([2000, 1900, 900]);
    assert.equal((await shrank.tried).under, true);
    assert.equal(shrank.fake.encoded.length, 3);
  });

  it("encodes once with no limit", async () => {
    const { tried, fake } = run([5_000_000], [], Infinity);
    assert.equal((await tried).under, true);
    assert.equal(fake.encoded.length, 1);
  });

  it("passes a failed retry on, and drops the attempt that was over", async () => {
    const { tried, fake } = run([2000]);
    await assert.rejects(tried, /not scripted/);
    assert.deepEqual(fake.encoded, [1000, 800]);
    assert.deepEqual(fake.dropped, [0]);
  });

  it("stops between attempts once canceled", async () => {
    const stop = new AbortController();
    const fake = encoder([2000, 1500]);
    const tried = tryToFit({
      videoKbps: 1000,
      target: TARGET,
      duration: DURATION,
      planner: planner([800, 600]),
      encode: fake.encode,
      onRetry: () => stop.abort(),
      signal: stop.signal,
    });
    await assert.rejects(tried, { name: "AbortError" });
    assert.deepEqual(fake.encoded, [1000], "no second encode after cancel");
    assert.deepEqual(fake.dropped, [0], "the over attempt isn't left behind");
  });
});

const source = (width: number, height: number) => ({ displayWidth: width, displayHeight: height }) as MediaInfo;
const plan = (width: number, height: number) =>
  ({ width, height, videoKbps: 5000, scaled: false }) as Plan;

/** A GPU that takes sizes whose short side is at most `most`, and records what it was asked. */
function gpu(most: number) {
  const asked: string[] = [];
  const takes = async (codec: string, width: number, height: number, kbps: number, fps: number) => {
    asked.push(`${codec} ${width}x${height} ${kbps} ${fps}`);
    return Math.min(width, height) <= most;
  };
  return { asked, takes };
}

describe("onTheGpu", () => {
  it("keeps a plan the GPU takes", async () => {
    const p = plan(1920, 1080);
    const { asked, takes } = gpu(1080);
    assert.deepEqual(await onTheGpu(source(1920, 1080), p, 60, "h264", takes), { plan: p, note: null });
    assert.deepEqual(asked, ["h264 1920x1080 5000 60"]);
  });

  it("steps down the ladder to the first size the GPU takes", async () => {
    const { asked, takes } = gpu(1080);
    const stepped = await onTheGpu(source(2560, 1440), plan(2560, 1440), 59.94, "av1", takes);
    assert.deepEqual(stepped, {
      plan: { width: 1920, height: 1080, videoKbps: 5000, scaled: true },
      note: "Scaled to 1080p: this GPU can't encode 1440p at 60 fps.",
    });
    assert.deepEqual(asked, ["av1 2560x1440 5000 59.94", "av1 1920x1080 5000 59.94"]);
  });

  it("steps a portrait video down by its short side", async () => {
    const { takes } = gpu(720);
    const stepped = await onTheGpu(source(1080, 1920), plan(1080, 1920), 30, "hevc", takes);
    assert.equal(stepped?.note, "Scaled to 720p: this GPU can't encode 1080p at 30 fps.");
    assert.deepEqual([stepped?.plan.width, stepped?.plan.height], [720, 1280]);
  });

  it("gives up when the GPU takes no size", async () => {
    const { asked, takes } = gpu(0);
    assert.equal(await onTheGpu(source(1280, 720), plan(1280, 720), 30, "h264", takes), null);
    assert.equal(asked.length, 1 + 3, "the plan, then 480p, 360p and 240p");
  });
});

describe("placeOnGpu", () => {
  it("encodes on the GPU at a size it takes", async () => {
    const placed = await placeOnGpu(source(2560, 1440), plan(2560, 1440), 30, { hardware: "no-preference", codec: "h264" }, gpu(1080).takes);
    assert.equal(placed.hardware, "prefer-hardware");
    assert.deepEqual([placed.plan.width, placed.plan.height], [1920, 1080]);
    assert.deepEqual(placed.notes, ["Scaled to 1080p: this GPU can't encode 1440p at 30 fps."]);
  });

  it("leaves the plan to the CPU encoder when no GPU size fits", async () => {
    const p = plan(1920, 1080);
    const placed = await placeOnGpu(source(1920, 1080), p, 30, { hardware: "no-preference", codec: "h264" }, gpu(0).takes);
    assert.equal(placed.plan, p, "the plan as made, unscaled");
    assert.equal(placed.hardware, "no-preference", "not forced onto the GPU, so `fit` reports the CPU");
    assert.deepEqual(placed.notes, ["No GPU encoder for this video here; the CPU encoder may not reach low limits."]);
  });

  it("doesn't ask the GPU when told to prefer software", async () => {
    const { asked, takes } = gpu(2160);
    const p = plan(1920, 1080);
    assert.deepEqual(await placeOnGpu(source(1920, 1080), p, 30, { hardware: "prefer-software", codec: "h264" }, takes), {
      plan: p,
      hardware: "prefer-software",
      notes: [],
    });
    assert.deepEqual(asked, []);
  });
});

describe("refuseOver", () => {
  function result(under: boolean, size: number) {
    let drops = 0;
    const fitted = { under, blob: { size }, drop: async () => void drops++, attempts: [{}, {}, {}] };
    return { fitted, drops: () => drops };
  }

  it("passes a result that fits and keeps its file", async () => {
    const { fitted, drops } = result(true, 900);
    await refuseOver(fitted, 1000);
    assert.equal(drops(), 0);
  });

  it("deletes a result that is over and fails with what to do", async () => {
    const { fitted, drops } = result(false, 1100);
    await assert.rejects(refuseOver(fitted, 1000), {
      message:
        "Could not get under the size limit: still 10.0% over after 3 tries, so nothing was saved. " +
        "Pick a larger size, keep a shorter part, or use the Sub20 desktop app.",
    });
    assert.equal(drops(), 1);
  });
});
