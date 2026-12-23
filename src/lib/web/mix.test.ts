// Which sound tracks Lite uses, and when each is heard (`mix.ts`), with made-up tracks: some only say whether they
// can be decoded, the others play a beep and are decoded the way Chromium does it.
import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { AudioSample, EncodedPacket } from "mediabunny";
import { RATE, hasHole, mix, sortSound, type Track } from "./mix.ts";

const track = (id: number, readable = true) => ({ id, canDecode: async () => readable });
const ids = (sorted: Awaited<ReturnType<typeof sortSound<ReturnType<typeof track>>>>) =>
  [sorted.carried?.id ?? null, sorted.others.map((t) => t.id), sorted.unreadable];

describe("Lite's sound tracks", () => {
  it("carries Mediabunny's pick and mixes the others", async () => {
    const tracks = [track(2), track(3), track(4)];
    assert.deepEqual(ids(await sortSound(tracks, tracks[1])), [3, [2, 4], []]);
  });

  it("leaves out a track the browser can't decode", async () => {
    const tracks = [track(2), track(3, false), track(4)];
    assert.deepEqual(ids(await sortSound(tracks, tracks[0])), [2, [4], [1]]);
  });

  it("carries the first readable track when the pick can't be decoded", async () => {
    const tracks = [track(2, false), track(3), track(4)];
    assert.deepEqual(ids(await sortSound(tracks, tracks[0])), [3, [4], [0]]);
  });

  it("carries nothing when none can be read, or there are none", async () => {
    const tracks = [track(2, false), track(3, false)];
    assert.deepEqual(ids(await sortSound(tracks, tracks[0])), [null, [], [0, 1]]);
    assert.deepEqual(ids(await sortSound([], null)), [null, [], []]);
  });
});

/** Frames in a packet, as AAC has them. */
const FRAMES = 1024;

/**
 * A track with packets from `from` to `to` but none in `holes`, silent but for a beep of one second at `beep`.
 * Decoding counts time from the first packet it is given, so a hole doesn't show in the samples' times.
 */
function made({ from = 0, to = 12, holes = [], beep = -9, rate = RATE, channels = 1, level = 0.5, written = (time: number) => time }: {
  from?: number; to?: number; holes?: number[][]; beep?: number; rate?: number; channels?: number; level?: number;
  /** A packet's time as the file has it. */
  written?: (time: number) => number;
}): Track {
  const packets: EncodedPacket[] = [];
  /** When each was recorded, whatever time it is given. */
  const recorded: number[] = [];
  for (let n = 0; from + (n * FRAMES) / rate < to; n++) {
    const at = from + (n * FRAMES) / rate;
    if (holes.some(([start, end]) => at >= start && at < end)) continue;
    packets.push(new EncodedPacket(new Uint8Array(1), "key", written(at), FRAMES / rate));
    recorded.push(at);
  }
  const before = (time: number) => packets.filter((p) => p.timestamp <= time).at(-1) ?? null;
  return {
    packets: {
      getPacket: async (time) => before(time),
      getFirstPacket: async () => packets[0] ?? null,
      getNextPacket: async (packet) => packets[packets.indexOf(packet) + 1] ?? null,
    },
    samples: {
      async *samples(start = 0, end = Infinity) {
        const first = before(start) ?? packets[0];
        for (let i = packets.indexOf(first), n = 0; i >= 0 && i < packets.length; i++, n++) {
          const timestamp = first.timestamp + (n * FRAMES) / rate;
          if (timestamp >= end) return;
          if (timestamp + FRAMES / rate <= start) continue;
          const data = new Float32Array(FRAMES * channels);
          // Its last channel only: the right one, or one of 5.1's surrounds.
          for (let f = 0; f < FRAMES; f++) {
            const t = recorded[i] + f / rate;
            if (t >= beep && t < beep + 1) data[(channels - 1) * FRAMES + f] = level;
          }
          yield new AudioSample({ data, format: "f32-planar", numberOfChannels: channels, sampleRate: rate, timestamp });
        }
      },
    },
  };
}

/** Times as an MKV has them that puts eight packets in a block and doesn't say how long they are: in the last block of
 * each cluster, 48 packets here, all eight read as the first's. */
const laced = (time: number) => {
  const n = Math.round((time * RATE) / FRAMES);
  return ((n % 48 >= 40 ? n - (n % 8) : n) * FRAMES) / RATE;
};

/** When the mix's right side is heard, from and to and for how long in seconds, how loud, and how long the mix is. */
async function heard(tracks: Track[], start = 0, end = Infinity) {
  let [from, to, loud, peak, length] = [NaN, NaN, 0, 0, 0];
  for await (const sample of mix(tracks, start, end)) {
    assert.equal(sample.timestamp, length, "each sample follows the one before");
    const right = new Float32Array(sample.numberOfFrames);
    sample.copyTo(right, { planeIndex: 1, format: "f32-planar" });
    right.forEach((value, i) => {
      if (value < 0.01) return;
      if (Number.isNaN(from)) from = sample.timestamp + i / RATE;
      to = sample.timestamp + i / RATE;
      loud += 1 / RATE;
      peak = Math.max(peak, value);
    });
    length += sample.numberOfFrames / RATE;
    sample.close();
  }
  return { from, to, loud, peak, length };
}

const near = (value: number, wanted: number, by = 0.03) => assert.ok(Math.abs(value - wanted) < by, `${value} should be ${wanted}`);

describe("Lite's mix keeps each track's time", () => {
  const silent = () => made({});
  const cases: [string, () => Track[], number][] = [
    ["a second track that starts 3 s in", () => [silent(), made({ from: 3, beep: 5 })], 5],
    ["a second track with a hole from 3 to 6 s", () => [silent(), made({ holes: [[3, 6]], beep: 8 })], 8],
    ["a first track that ends at 4 s", () => [made({ to: 4 }), made({ beep: 8 })], 8],
    ["a first track that starts 3 s in", () => [made({ from: 3, beep: 5 }), silent()], 5],
    ["a first track with a hole from 3 to 6 s", () => [made({ holes: [[3, 6]], beep: 8 }), silent()], 8],
    ["a track at another rate, with a hole", () => [silent(), made({ rate: 44100, holes: [[3, 6]], beep: 8 })], 8],
  ];
  for (const [name, tracks, beep] of cases) {
    it(name, async () => {
      const whole = await heard(tracks());
      near(whole.from, beep);
      near(whole.to, beep + 1);
      near(whole.length, 12);
      // Trimmed, one of them to begin inside the hole.
      for (const start of [1, 4]) {
        const trimmed = await heard(tracks(), start, 11);
        near(trimmed.from, beep - start);
        near(trimmed.to, beep + 1 - start);
        assert.equal(trimmed.length, 11 - start);
      }
    });
  }

  it("doesn't let small holes add up", async () => {
    // Three packets in every half second, 0.9 s in all before the beep.
    const holes = Array.from({ length: 14 }, (_, i) => [i / 2 + 0.3, i / 2 + 0.36]);
    const { from, to, length } = await heard([silent(), made({ holes, beep: 8 })]);
    near(from, 8, 0.1);
    near(to, 9, 0.1);
    near(length, 12);
  });

  it("drops nothing where several packets share one time", async () => {
    const { from, loud, length } = await heard([made({ beep: 2, written: laced }), silent()]);
    near(from, 2);
    near(loud, 1);
    near(length, 12);
  });

  it("leaves an ordinary clip's sound as it was", async () => {
    const { from, to, peak, length } = await heard([made({ beep: 2 }), silent()]);
    near(from, 2, 2 / RATE);
    near(to, 3, 2 / RATE);
    near(peak, 0.5, 1e-6);
    near(length, 12);
  });

  it("holds the sum of two loud tracks under the limit", async () => {
    const { peak } = await heard([made({ beep: 2, level: 0.8 }), made({ beep: 2, level: 0.8 })]);
    near(peak, 0.95, 1e-6);
  });

  it("keeps 5.1's surrounds", async () => {
    near((await heard([made({ beep: 2, channels: 6 }), silent()])).peak, 0.5 * Math.SQRT1_2, 1e-6);
  });

  it("makes nothing of tracks with no sound in the kept part", async () => {
    assert.equal((await heard([made({ to: 4 }), made({ to: 4 })], 6, 10)).length, 0);
  });
});

describe("a hole in the only sound track", () => {
  const holed = [[3, 6]];
  it("is found, one large or several small that add up", async () => {
    assert.equal(await hasHole(made({ holes: holed }), 0, Infinity), true);
    assert.equal(await hasHole(made({ holes: Array.from({ length: 8 }, (_, i) => [i + 0.3, i + 0.36]) }), 0, Infinity), true);
    assert.equal(await hasHole(made({ holes: holed }), 4, 11), true, "the kept part begins inside it");
  });

  it("doesn't count outside the kept part", async () => {
    assert.equal(await hasHole(made({ holes: holed }), 7, 11), false);
    assert.equal(await hasHole(made({ holes: holed }), 0, 2), false);
  });

  it("isn't seen in an ordinary track, one that starts late, or times rounded to the millisecond as MKV has them", async () => {
    assert.equal(await hasHole(made({}), 0, Infinity), false);
    assert.equal(await hasHole(made({ from: 3 }), 0, Infinity), false);
    const written = (time: number) => Math.round(time * 1000) / 1000;
    assert.equal(await hasHole(made({ rate: 44100, to: 600, written }), 0, Infinity), false);
  });

  it("isn't a block of packets that share one time, and is still found after one", async () => {
    assert.equal(await hasHole(made({ written: laced }), 0, Infinity), false);
    assert.equal(await hasHole(made({ written: laced, holes: holed }), 0, Infinity), true);
  });

  it("isn't looked for once the job is canceled", async () => {
    await assert.rejects(hasHole(made({}), 0, Infinity, AbortSignal.abort()), { name: "AbortError" });
  });
});
