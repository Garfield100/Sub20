import assert from "node:assert/strict";
import { test } from "node:test";
import {
  DEFAULT_CQ, cqAttempt, normalizeCq, parkCq, selectedEncoder, syncCqCapability,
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

test("parking preserves even CQ zero", () => {
  const value = options({ cq: 0, cqValue: DEFAULT_CQ });
  parkCq(value);
  assert.equal(value.cq, null);
  assert.equal(value.cqValue, 0);
  normalizeCq(value);
  assert.equal(value.cqValue, 0);
});

test("fixed bitrate and audio-only park CQ without losing its value", () => {
  for (const overrides of [{ videoKbps: 2500 }, { audioOnly: true }]) {
    const value = options({ cq: 25, cqValue: DEFAULT_CQ, ...overrides });
    normalizeCq(value);
    assert.equal(value.cq, null);
    assert.equal(value.cqValue, 25);
  }
});

test("encoder capability gates both parking and plan text", () => {
  const report = makeReport(encoder("h264_qsv", false), encoder("libx264", true));
  const unsupported = options({ encoder: "h264_qsv", cq: 25, cqValue: DEFAULT_CQ });
  assert.equal(cqAttempt(unsupported, report, new Set()), null);
  syncCqCapability(unsupported, report, new Set());
  assert.equal(unsupported.cq, null);
  assert.equal(unsupported.cqValue, 25);

  const supported = options({ encoder: "libx264", cq: 0, cqValue: DEFAULT_CQ });
  assert.equal(cqAttempt(supported, report, new Set()), 0);
  syncCqCapability(supported, report, new Set());
  assert.equal(supported.cq, 0);

  assert.equal(cqAttempt(supported, null, new Set()), null, "an unknown report must not promise CQ");
});

test("encoder selection honors explicit choices and disabled automatic choices", () => {
  const report = makeReport(encoder("h264_nvenc", true), encoder("h264_qsv", false), encoder("libx264", true));
  const automatic = options();
  assert.equal(selectedEncoder(report, automatic, new Set(["h264_nvenc", "h264_qsv"]))?.name, "libx264");
  const explicit = options({ encoder: "h264_qsv" });
  assert.equal(selectedEncoder(report, explicit, new Set(["h264_qsv"]))?.name, "h264_qsv");
});
