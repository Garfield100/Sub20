import assert from "node:assert/strict";
import { test } from "node:test";
import {
  DEFAULT_CQ, MAX_CQ, MIN_CQ, clampCq, cqAttempt, normalizeCq, parkCq, selectedEncoder,
} from "./cq.ts";
import type { Codec, EncodeOptions, EncoderStatus, Report } from "./types.ts";

function options(overrides: Partial<EncodeOptions> = {}): EncodeOptions {
  return {
    targetMb: 20, videoKbps: null, cq: null, cqValue: DEFAULT_CQ, codec: "h264", encoder: null,
    audio: "aac", audioKbps: 128, effort: "p4", tune: "hq", container: "mp4", autoResolution: true,
    minAutoHeight: 240, maxShortSide: null, maxWidth: null, maxHeight: null, maxFps: null,
    audioOnly: false, fastFinalize: false, hardwareDecode: false, mixAudio: true, ...overrides,
  };
}

function encoder(name: string, supportsCq: boolean, codec: Codec = "h264"): EncoderStatus {
  return {
    name, label: name, codec, family: "cpu", familyLabel: "CPU", supportsCq,
    state: "works", detail: null, device: null,
  };
}

function makeReport(...encoders: EncoderStatus[]): Report {
  return { encoders, ffmpegVersion: null, checkedAt: 0, toneMap: true };
}

test("normalization keeps legacy enabled values and values saved while off", () => {
  const legacy = options({ cq: 28, cqValue: DEFAULT_CQ });
  normalizeCq(legacy);
  assert.equal(legacy.cq, 28);
  assert.equal(legacy.cqValue, 28);

  const off = options({ cq: null, cqValue: 28 });
  normalizeCq(off);
  assert.equal(off.cq, null);
  assert.equal(off.cqValue, 28);

  const missing = { ...options(), cqValue: undefined } as unknown as EncodeOptions;
  normalizeCq(missing);
  assert.equal(missing.cqValue, DEFAULT_CQ);
});

test("normalization migrates CQ zero and clamps parked slider values", () => {
  const legacy = options({ cq: 0, cqValue: DEFAULT_CQ });
  normalizeCq(legacy);
  assert.equal(legacy.cq, MIN_CQ);
  assert.equal(legacy.cqValue, MIN_CQ);
  assert.equal(cqAttempt(legacy, makeReport(encoder("libx264", true)), new Set()), MIN_CQ);

  const off = options({ cq: null, cqValue: 0 });
  normalizeCq(off);
  assert.equal(off.cq, null);
  assert.equal(off.cqValue, MIN_CQ);
  assert.equal(clampCq(MAX_CQ + 1), MAX_CQ);
  assert.equal(clampCq(Number.NaN), DEFAULT_CQ);

  for (const quality of [-1, 1.5, MAX_CQ + 1, Number.NaN, Number.POSITIVE_INFINITY]) {
    const invalid = options({ cq: quality, cqValue: DEFAULT_CQ });
    normalizeCq(invalid);
    assert.equal(invalid.cq, null, `normalized invalid CQ ${quality}`);
    assert.equal(invalid.cqValue, DEFAULT_CQ);
  }
});

test("parking preserves the chosen value on the supported scale", () => {
  const value = options({ cq: 28, cqValue: DEFAULT_CQ });
  parkCq(value);
  assert.equal(value.cq, null);
  assert.equal(value.cqValue, 28);
  normalizeCq(value);
  assert.equal(value.cqValue, 28);
});

test("fixed bitrate and audio-only park CQ without losing its value", () => {
  for (const overrides of [{ videoKbps: 2500 }, { audioOnly: true }]) {
    const value = options({ cq: 25, cqValue: DEFAULT_CQ, ...overrides });
    normalizeCq(value);
    assert.equal(value.cq, null);
    assert.equal(value.cqValue, 25);
  }
});

test("an unsupported encoder hides CQ without clearing its saved value", () => {
  const report = makeReport(encoder("h264_qsv", false), encoder("libx264", true));
  const value = options({ encoder: "h264_qsv", cq: 25, cqValue: DEFAULT_CQ });
  normalizeCq(value);
  assert.equal(cqAttempt(value, report, new Set()), null);
  assert.equal(value.cq, 25, "merely looking at an unsupported encoder must not park CQ");
  assert.equal(value.cqValue, 25);

  value.encoder = "libx264";
  normalizeCq(value);
  assert.equal(cqAttempt(value, report, new Set()), 25, "CQ returns with a supported encoder");
  assert.equal(value.cq, 25);
  assert.equal(cqAttempt(value, null, new Set()), null, "an unknown report must not promise CQ");
});

test("CQ attempts reject values outside the shared range", () => {
  const report = makeReport(encoder("libx264", true));
  for (const quality of [-1, 0, 1.5, MAX_CQ + 1, Number.NaN]) {
    const value = options({ cq: quality });
    assert.equal(cqAttempt(value, report, new Set()), null);
  }
});

test("encoder selection honors explicit choices and disabled automatic choices", () => {
  const report = makeReport(encoder("h264_nvenc", true), encoder("h264_qsv", false), encoder("libx264", true));
  const automatic = options();
  assert.equal(selectedEncoder(report, automatic, new Set(["h264_nvenc", "h264_qsv"]))?.name, "libx264");
  const explicit = options({ encoder: "h264_qsv" });
  assert.equal(selectedEncoder(report, explicit, new Set(["h264_qsv"]))?.name, "h264_qsv");
});

test("an encoder that doesn't work gives way to the CPU's, as in the engine", () => {
  const broken = (name: string, codec: Codec = "h264"): EncoderStatus => ({ ...encoder(name, false, codec), state: "failed" });
  const report = makeReport(broken("h264_qsv"), encoder("h264_nvenc", true), encoder("libx264", true));
  const value = options({ encoder: "h264_qsv", cq: 25 });
  assert.equal(selectedEncoder(report, value, new Set())?.name, "libx264", "the CPU's, not another card's");
  assert.equal(cqAttempt(value, report, new Set()), 25, "the job tries it, so the window says so");
  assert.equal(selectedEncoder(report, value, new Set(["libx264"]))?.name, "libx264", "switched off or not");
  assert.equal(selectedEncoder(makeReport(broken("h264_qsv")), value, new Set()), null, "the job can't run");

  const allOff = new Set(["h264_nvenc", "libx264"]);
  assert.equal(selectedEncoder(report, options(), allOff)?.name, "libx264");
  const av1 = makeReport(encoder("libaom-av1", false, "av1"), encoder("libsvtav1", false, "av1"));
  assert.equal(selectedEncoder(av1, options({ codec: "av1" }), new Set())?.name, "libsvtav1");
});
