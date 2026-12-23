// The part of Sub20 Lite's encode that decides rather than encodes: the GPU
// or the CPU, the size the GPU takes, how many times to encode before a
// result fits, and refusing one that doesn't. It has no
// Mediabunny or browser in it, so `node --test` runs it (`attempts.test.ts`);
// `fit.ts` hands it the real encoder, planner and GPU question.

import type { Codec, MediaInfo, Plan } from "../types";
import type { FitSettings } from "./fit";
import type { Planner } from "./planner";
import { LADDER, scaled } from "./gpu.ts";

export interface Attempt {
  videoKbps: number;
  bytes: number;
  seconds: number;
  /** Set when this attempt used constant quality rather than a bitrate target. */
  quantizer?: number;
}

/** A CQ conversion stopped after its output crossed the size ceiling. */
export class ConstantQualityMiss extends Error {
  readonly bytes: number;

  constructor(bytes: number) {
    super(`Constant-quality attempt wrote ${bytes} bytes, over the size ceiling.`);
    this.name = "ConstantQualityMiss";
    this.bytes = bytes;
  }
}

/** One attempt's file, and how to delete it. */
export interface Made {
  blob: { size: number };
  drop: () => Promise<void>;
}

/** Whether the GPU encodes `codec` at this size, bitrate and frame rate (`gpuTakes` in `gpu.ts`). */
export type GpuTakes = (codec: Codec, width: number, height: number, kbps: number, fps: number) => Promise<boolean>;

/** A retry that shrinks the file by less than this means the encoder is at its floor (as in `crates/core/src/engine.rs`). */
const FLOOR_SHRINK = 0.95;

/**
 * The plan at the largest size the GPU can take, at the same frame rate.
 * The backend plans within what the GPU takes (`gpu.ts`), so this changes
 * nothing then; it is the safety net for a GPU that refuses the exact
 * bitrate, or a plan made without asking.
 */
export async function onTheGpu(
  source: MediaInfo,
  plan: Plan,
  fps: number,
  codec: Codec,
  gpuTakes: GpuTakes,
): Promise<{ plan: Plan; note: string | null } | null> {
  if (await gpuTakes(codec, plan.width, plan.height, plan.videoKbps, fps)) return { plan, note: null };
  const asked = Math.min(plan.width, plan.height);
  for (const side of LADDER.filter((s) => s < asked)) {
    const { width, height } = scaled(source, side);
    if (await gpuTakes(codec, width, height, plan.videoKbps, fps)) {
      return {
        plan: { ...plan, width, height, scaled: true },
        note: `Scaled to ${side}p: this GPU can't encode ${asked}p at ${Math.round(fps)} fps.`,
      };
    }
  }
  return null;
}

/**
 * Where the encode runs: on the GPU, at a size it takes, or (when it takes
 * none) left to the browser with `settings.hardware` as asked, which means
 * its CPU encoder. `prefer-software` doesn't ask the GPU.
 */
export async function placeOnGpu(
  source: MediaInfo,
  plan: Plan,
  fps: number,
  settings: Pick<FitSettings, "hardware" | "codec">,
  gpuTakes: GpuTakes,
): Promise<{ plan: Plan; hardware: FitSettings["hardware"]; notes: string[] }> {
  if (settings.hardware === "prefer-software") return { plan, hardware: settings.hardware, notes: [] };
  const gpu = await onTheGpu(source, plan, fps, settings.codec, gpuTakes);
  if (!gpu) {
    return { plan, hardware: settings.hardware, notes: ["No GPU encoder for this video here; the CPU encoder may not reach low limits."] };
  }
  return { plan: gpu.plan, hardware: "prefer-hardware", notes: gpu.note ? [gpu.note] : [] };
}

export interface Tries<M extends Made> {
  /** The plan's video bitrate, where the first attempt starts. */
  videoKbps: number;
  /** Try this quantizer first, then use the normal bitrate path if it misses. */
  quantizer?: number;
  /** The limit in bytes; `Infinity` when there is none. */
  target: number;
  duration: number;
  planner: Pick<Planner, "lowerBitrate" | "sizeRetries">;
  /** Encodes once at `videoKbps`, or at `quantizer` when supplied; attempts count from 0. */
  encode: (attempt: number, videoKbps: number, quantizer?: number) => Promise<M>;
  /** An attempt came out over and the next one starts at `videoKbps`. */
  onRetry?: (attempt: number, overPercent: number, videoKbps: number) => void;
  signal?: AbortSignal;
}

export interface Tried<M extends Made> {
  /** The last attempt's file, whether or not it fits; the caller drops it when it isn't kept. */
  made: M;
  attempts: Attempt[];
  under: boolean;
  notes: string[];
}

/**
 * Encodes until the result fits, the same rule as the desktop engine: each
 * over-limit attempt is encoded again at `lowerBitrate`, up to `sizeRetries`
 * times, and stops early when a retry barely shrinks the file. An optional
 * quantizer gets one attempt before that normal retry budget starts.
 */
export async function tryToFit<M extends Made>(tries: Tries<M>): Promise<Tried<M>> {
  const { target, duration, planner, encode, onRetry, signal } = tries;
  const attempts: Attempt[] = [];
  const notes: string[] = [];
  const cqAttempts = tries.quantizer === undefined ? 0 : 1;
  let videoKbps = tries.videoKbps;
  let made: M | null = null;
  try {
    for (let n = 0; n <= planner.sizeRetries + cqAttempts; n++) {
      signal?.throwIfAborted();
      const began = performance.now();
      const over: M | null = made;
      const quantizer = n === 0 ? tries.quantizer : undefined;
      try {
        made = await encode(n, videoKbps, quantizer);
      } catch (error) {
        if (quantizer === undefined) throw error;
        if (error instanceof ConstantQualityMiss) {
          // The encoder cleaned up its partial output. Record the bytes it
          // observed so this is a real miss, not a generic encode failure.
          made = null;
          await over?.drop();
          const size = error.bytes;
          attempts.push({
            videoKbps,
            bytes: size,
            seconds: (performance.now() - began) / 1000,
            quantizer,
          });
          const overPercent = (size / target - 1) * 100;
          notes.push(`Constant-quality result was ${overPercent.toFixed(1)}% over the limit; trying normal size fitting.`);
          videoKbps = tries.videoKbps;
          onRetry?.(n + 1, overPercent, videoKbps);
        } else {
          notes.push("Constant-quality encoding failed; trying normal size fitting.");
          videoKbps = tries.videoKbps;
        }
        continue;
      }
      // An attempt that came out over is never kept.
      await over?.drop();
      const size = made.blob.size;
      attempts.push({
        videoKbps,
        bytes: size,
        seconds: (performance.now() - began) / 1000,
        ...(quantizer === undefined ? {} : { quantizer }),
      });
      if (size <= target) break;
      const overPercent = (size / target - 1) * 100;
      if (quantizer !== undefined) {
        notes.push(`Constant-quality result was ${overPercent.toFixed(1)}% over the limit; trying normal size fitting.`);
        videoKbps = tries.videoKbps;
        onRetry?.(n + 1, overPercent, videoKbps);
        continue;
      }
      const previous = attempts[attempts.length - 2];
      if (previous && previous.quantizer === undefined && size > previous.bytes * FLOOR_SHRINK) {
        notes.push(`The encoder won't go below ${Math.round((size * 8) / 1000 / duration)} kbps here.`);
        break;
      }
      if (n === planner.sizeRetries + cqAttempts) break;
      videoKbps = planner.lowerBitrate(videoKbps, size, target, duration);
      onRetry?.(n + 1, overPercent, videoKbps);
    }
  } catch (error) {
    // Canceled or failed: the last finished attempt was over, so it goes too.
    await made?.drop();
    throw error;
  }
  return { made: made!, attempts, under: made!.blob.size <= target, notes };
}

/**
 * A result over the limit is never kept: its file is deleted and the job
 * fails with what to do instead. A result that fits passes.
 */
export async function refuseOver(
  fitted: { under: boolean; blob: { size: number }; drop: () => Promise<void>; attempts: unknown[] },
  targetBytes: number | null,
): Promise<void> {
  if (fitted.under) return;
  await fitted.drop();
  const over = ((fitted.blob.size / (targetBytes ?? fitted.blob.size)) - 1) * 100;
  throw new Error(
    `Could not get under the size limit: still ${over.toFixed(1)}% over after ${fitted.attempts.length} tries, so nothing was saved. ` +
      `Pick a larger size, keep a shorter part, or use the Sub20 desktop app.`,
  );
}
