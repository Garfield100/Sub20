// Lite's settings as they are read back (`settings.ts`).
import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { settingsFrom } from "./settings.ts";

/** The sizes offered to a visitor whose browser kept `sizes`. */
const offered = (sizes: number[]) => settingsFrom(JSON.stringify({ ...settingsFrom(null), sizes })).sizes;

describe("Lite's saved settings", () => {
  it("start with the desktop's sizes", () => {
    assert.deepEqual(settingsFrom(null).sizes, [20, 50, 100, 1024]);
  });

  it("drop a size kept twice, and put the rest in order", () => {
    assert.deepEqual(offered([20, 50, 8, 50, 8]), [8, 20, 50]);
  });

  it("move a list nobody edited to the current one", () => {
    assert.deepEqual(offered([10, 20, 50, 500]), [20, 50, 100, 1024]);
    assert.deepEqual(offered([10, 20, 50, 100]), [20, 50, 100, 1024]);
  });

  it("leave an edited list alone", () => {
    assert.deepEqual(offered([10, 20, 50, 250, 500]), [10, 20, 50, 250, 500]);
    assert.deepEqual(offered([10, 20]), [10, 20]);
  });

  it("keep what else was saved, fill in what an older Lite didn't have, and never a folder watch", () => {
    const watch = { ...settingsFrom(null).watch, enabled: true };
    const saved = settingsFrom(JSON.stringify({ defaultProfile: "Mine", watch }));
    assert.equal(saved.defaultProfile, "Mine");
    assert.equal(saved.watch.enabled, false);
    assert.deepEqual(saved.sizes, [20, 50, 100, 1024]);
  });

  it("one visitor's changes never reach the defaults", () => {
    settingsFrom(null).sizes.push(8);
    offered([10, 20, 50, 500]).push(8);
    assert.deepEqual(settingsFrom(null).sizes, [20, 50, 100, 1024]);
  });
});
