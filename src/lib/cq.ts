import type { EncodeOptions, EncoderStatus, Report } from "./types";

export const DEFAULT_CQ = 20;

/** The demo backend mirrors the desktop mapping; real reports carry Rust's answer. */
const DEMO_CQ_ENCODERS: ReadonlySet<string> = new Set([
  "libx264", "libx265", "libsvtav1", "libaom-av1",
  "h264_nvenc", "hevc_nvenc", "av1_nvenc", "h264_vaapi", "hevc_vaapi",
]);

export function demoSupportsCq(name: string): boolean {
  return DEMO_CQ_ENCODERS.has(name);
}

/** The encoder the options UI and plan text should describe. */
export function selectedEncoder(
  report: Report | null,
  options: EncodeOptions,
  disabled: ReadonlySet<string>,
): EncoderStatus | null {
  const encoders = report?.encoders ?? [];
  if (options.encoder) return encoders.find((encoder) => encoder.name === options.encoder) ?? null;
  const working = encoders.filter((encoder) => encoder.codec === options.codec && encoder.state === "works");
  return working.find((encoder) => !disabled.has(encoder.name)) ?? working[0] ?? null;
}

/** Fill defaults from older profiles and park CQ in modes that ignore it. */
export function normalizeCq(options: EncodeOptions): void {
  options.cqValue = options.cq ?? options.cqValue ?? DEFAULT_CQ;
  if (options.videoKbps || options.audioOnly) options.cq = null;
}

/** Turn off the attempt without forgetting the chosen slider value. */
export function parkCq(options: EncodeOptions): void {
  if (options.cq === null) return;
  options.cqValue = options.cq;
  options.cq = null;
}

/** Park CQ when the selected encoder has no confirmed mapping. Unknown reports wait. */
export function syncCqCapability(
  options: EncodeOptions,
  report: Report | null,
  disabled: ReadonlySet<string>,
): void {
  const encoder = selectedEncoder(report, options, disabled);
  if (encoder && !encoder.supportsCq) parkCq(options);
}

/** The CQ attempt the plan may advertise now, rather than a saved preference. */
export function cqAttempt(
  options: EncodeOptions,
  report: Report | null,
  disabled: ReadonlySet<string>,
): number | null {
  if (options.cq === null || options.videoKbps || options.audioOnly) return null;
  return selectedEncoder(report, options, disabled)?.supportsCq ? options.cq : null;
}
