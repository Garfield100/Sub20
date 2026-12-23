// Sub20 Lite's settings: what a new visitor starts with, and what a returning
// one saved in this browser, put right the way `Settings::tidy` does it on the
// desktop. No browser in it, so `node --test` runs it (`settings.test.ts`).

import type { EncodeOptions, Settings } from "../types";
import { DEFAULT_CQ } from "../cq.ts";
import { DISCORD_TIERS } from "../format.ts";

const OPTIONS: EncodeOptions = {
  targetMb: 20, videoKbps: null, cq: null, cqValue: DEFAULT_CQ, codec: "h264", encoder: null, audio: "aac", audioKbps: 128, effort: "p4", tune: "hq",
  container: "mp4", autoResolution: true, minAutoHeight: 240, maxShortSide: null, maxWidth: null, maxHeight: null,
  maxFps: null, audioOnly: false, fastFinalize: false, hardwareDecode: false, mixAudio: true,
};

const SETTINGS: Settings = {
  profiles: [{ name: "Everyday", options: OPTIONS }],
  defaultProfile: "Everyday",
  // The desktop's list: Discord's limits.
  sizes: Object.keys(DISCORD_TIERS).map(Number),
  disabledEncoders: [],
  outputMode: "sameFolder",
  outputFolder: null,
  historyEnabled: false,
  historyKeepDays: 0,
  parallelJobs: 1,
  ffmpegFolder: null,
  checkUpdates: false,
  lastOptions: null,
  watch: {
    enabled: false, folder: null, profile: null, outputMode: "sameFolder", outputFolder: null, originals: "keep",
    existing: "newOnly", recursive: false, stableSeconds: 5, pollSeconds: 5, notify: false, compress: false, keepWatching: false,
    startAtSignIn: false,
  },
};

/** The lists Lite started with before the current one. A saved list equal to one was never edited, so it moves on. */
// shortcut: a list edited into one of these is taken for it at the next visit, as on the desktop; mark edited lists if anyone minds.
const OLD_SIZES = [[10, 20, 50, 500], [10, 20, 50, 100]];

/** The settings to open with, from what this browser kept (null on a first visit). */
export function settingsFrom(saved: string | null): Settings {
  if (!saved) return structuredClone(SETTINGS);
  const settings: Settings = { ...structuredClone(SETTINGS), ...JSON.parse(saved), watch: SETTINGS.watch };
  // The same size twice stops the size picker and Settings from drawing.
  const sizes = [...new Set(settings.sizes)].sort((a, b) => a - b);
  settings.sizes = OLD_SIZES.some((old) => String(old) === String(sizes)) ? [...SETTINGS.sizes] : sizes;
  return settings;
}
