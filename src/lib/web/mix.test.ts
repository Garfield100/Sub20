// Which sound tracks Lite uses (`mix.ts`, `sortSound`), with tracks that only say whether they can be decoded.
import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { sortSound } from "./mix.ts";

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
