import type { Codec, EncodeOptions, EncoderStatus, Report } from "./types";

export const MIN_CQ = 1;
export const MAX_CQ = 51;
export const DEFAULT_CQ = 20;

/** Keep a saved or picked value on the shared, nonzero CQ scale. */
export function clampCq(value: number): number {
  if (!Number.isFinite(value)) return DEFAULT_CQ;
  return Math.min(MAX_CQ, Math.max(MIN_CQ, Math.round(value)));
}

/** The demo backend mirrors the desktop mapping; real reports carry Rust's answer. */
const DEMO_CQ_ENCODERS: ReadonlySet<string> = new Set([
  "libx264", "libx265", "libsvtav1", "libaom-av1",
  "h264_nvenc", "hevc_nvenc", "av1_nvenc", "h264_vaapi", "hevc_vaapi",
]);

export function demoSupportsCq(name: string): boolean {
  return DEMO_CQ_ENCODERS.has(name);
}

/** Each codec's CPU encoder, which a job falls back on (`Codec::cpu_encoder` in Rust). */
const CPU_ENCODER: Record<Codec, string> = { h264: "libx264", hevc: "libx265", av1: "libsvtav1" };

/** The encoder a job will use, or null when none works. The same rule as `choose_encoder` in `engine.rs`. */
export function selectedEncoder(
  report: Report | null,
  options: EncodeOptions,
  disabled: ReadonlySet<string>,
): EncoderStatus | null {
  const encoders = report?.encoders ?? [];
  const working = encoders.filter((encoder) => encoder.state === "works");
  const cpu = (codec: Codec) => working.find((encoder) => encoder.name === CPU_ENCODER[codec]) ?? null;
  if (options.encoder) {
    const picked = encoders.find((encoder) => encoder.name === options.encoder);
    return picked?.state === "works" ? picked : cpu(picked?.codec ?? options.codec);
  }
  // libaom is never picked by itself (`NEVER_AUTOMATIC`).
  return working.find((encoder) => encoder.codec === options.codec && !disabled.has(encoder.name) && encoder.name !== "libaom-av1")
    ?? cpu(options.codec);
}

/** Fill defaults from older profiles and park CQ in modes that ignore it. */
export function normalizeCq(options: EncodeOptions): void {
  const requested = options.cq;
  if (requested === null || requested === undefined) {
    options.cq = null;
  } else {
    // CQ 0 was valid in an earlier profile, but zero means different things to
    // different encoders. Move only that legacy value to the new minimum;
    // negative, fractional, and above-range values are invalid.
    const valid = Number.isInteger(requested) && requested >= 0 && requested <= MAX_CQ;
    options.cq = valid ? clampCq(requested) : null;
  }
  options.cqValue = clampCq(options.cq ?? options.cqValue ?? DEFAULT_CQ);
  if (options.videoKbps || options.audioOnly) options.cq = null;
}

/** Turn off the attempt without forgetting the chosen slider value. */
export function parkCq(options: EncodeOptions): void {
  if (options.cq === null || options.cq === undefined) {
    options.cq = null;
    return;
  }
  options.cqValue = clampCq(options.cq);
  options.cq = null;
}

/** The CQ attempt the plan may advertise now, rather than a saved preference. */
export function cqAttempt(
  options: EncodeOptions,
  report: Report | null,
  disabled: ReadonlySet<string>,
): number | null {
  if (
    options.cq == null || !Number.isInteger(options.cq) || options.cq < MIN_CQ || options.cq > MAX_CQ ||
    options.videoKbps || options.audioOnly
  ) {
    return null;
  }
  return selectedEncoder(report, options, disabled)?.supportsCq ? options.cq : null;
}
