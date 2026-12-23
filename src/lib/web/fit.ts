// Sub20 Lite's encode path: trim, scale and encode a video in the browser
// with WebCodecs (through Mediabunny). An optional quantizer attempt comes
// first; an over-limit result falls back to the same lower-bitrate retries as
// the desktop engine. Nothing leaves the machine.

import {
  ALL_FORMATS, BlobSource, BufferTarget, Conversion, Input, Mp4OutputFormat, Output, Quality, StreamTarget, canEncodeAudio,
  type AudioCodec, type VideoSample,
} from "mediabunny";
import type { Codec, MediaInfo, Plan } from "../types";
import { gpuTakes } from "./gpu";
import { ConstantQualityMiss, placeOnGpu, tryToFit, type Attempt } from "./attempts";
import { Mixer, RATE, sortSound } from "./mix";
import { DISK_FROM_BYTES, newResult, resultsFolder } from "./store";
import { loadPlanner } from "./planner";

export interface FitSettings {
  bitrateMode: "variable" | "constant";
  /** Optional CQ/CRF first attempt; bitrate remains the compatibility fallback. */
  quantizer?: number;
  hardware: "no-preference" | "prefer-hardware" | "prefer-software";
  /** Mix every sound track into one (`mix.ts`); off keeps the first. */
  mixAudio: boolean;
  /** Convert an HDR source (PQ or HLG) to ordinary colour. */
  toneMap: boolean;
  /** The video codec, one this browser encodes (`gpu.ts`, `codecFor`). */
  codec: Codec;
}

/** Mediabunny's names for the codecs. */
const MEDIABUNNY = { h264: "avc", hevc: "hevc", av1: "av1" } as const;

/**
 * Draws each frame of an HDR video into an ordinary-colour (sRGB) canvas,
 * which makes the browser convert it on the way, and hands the canvas to
 * the encoder in its place. Mediabunny's resize already draws through a
 * canvas, so a scaled clip came out converted anyway; this does the same at
 * the source's size. Measured November 2026 on a generated clip with white
 * at 203 nits (as phones and games master it): saturation 80 against the
 * desktop's Mobius 97 and the original's 114 (untreated 25), right in hue
 * and about a fifth darker. The decoded frames are opaque GPU frames
 * (`format` null), so the desktop's own curve can't be run on their values.
 */
function toOrdinaryColour(width: number, height: number) {
  const canvas = new OffscreenCanvas(width, height);
  const context = canvas.getContext("2d", { colorSpace: "srgb", alpha: false })!;
  return (sample: VideoSample) => {
    sample.draw(context, 0, 0, width, height);
    return canvas;
  };
}

export type { Attempt };

export interface Fitted {
  /** The plan as encoded: smaller than asked when the GPU couldn't take the size. */
  plan: Plan;
  fps: number;
  attempts: Attempt[];
  /** The last attempt's file, whether or not it fits: in memory, or read from disk (`store.ts`). */
  blob: Blob;
  /** Deletes the file from disk when it was written there; call it for a result that isn't kept. */
  drop: () => Promise<void>;
  under: boolean;
  audio: AudioCodec | null;
  /** The browser's GPU encoder did the work, not its CPU one. */
  hardware: boolean;
  /** What was changed from the plan, or why it missed, in words. */
  notes: string[];
}

export interface FitEvents {
  /** Each attempt's progress, 0 to 1; attempts count from 0. */
  onProgress?: (attempt: number, fraction: number) => void;
  /** An attempt came out over and the next one starts at `videoKbps`. */
  onRetry?: (attempt: number, overPercent: number, videoKbps: number) => void;
  /** Stops the encode; `fit` then throws an `AbortError`. */
  signal?: AbortSignal;
}

/** Reads what the planner needs from a file. */
export async function probe(file: File): Promise<MediaInfo> {
  const input = new Input({ source: new BlobSource(file), formats: ALL_FORMATS });
  try {
    const video = await input.getPrimaryVideoTrack();
    const { carried: audio, others, unreadable } = await sortSound(await input.getAudioTracks(), await input.getPrimaryAudioTrack());
    const duration = await input.computeDuration();
    const stats = video ? await video.computePacketStats(240) : null;
    // A plain string: TypeScript's DOM types list only the SDR transfer names.
    const transfer: string | null = video ? ((await video.getColorSpace()).transfer ?? null) : null;
    return {
      duration,
      sizeBytes: file.size,
      hasVideo: !!video,
      hasAudio: !!audio,
      width: video?.codedWidth ?? 0,
      height: video?.codedHeight ?? 0,
      displayWidth: video?.displayWidth ?? 0,
      displayHeight: video?.displayHeight ?? 0,
      rotation: video?.rotation ?? 0,
      fps: stats ? Math.round(stats.averagePacketRate * 100) / 100 : null,
      videoCodec: video?.codec ?? null,
      pixelFormat: null,
      videoKbps: stats ? Math.round(stats.averageBitrate / 1000) : null,
      audioCodec: audio?.codec ?? null,
      audioKbps: null,
      audioChannels: audio?.numberOfChannels ?? null,
      audioTracks: audio ? 1 + others.length : 0,
      unreadableAudio: unreadable,
      hdr: transfer === "pq" ? "pq" : transfer === "hlg" ? "hlg" : null,
    };
  } finally {
    input.dispose();
  }
}

/** AAC where this browser can encode it (Discord plays it everywhere), else Opus. */
async function audioCodec(kbps: number): Promise<AudioCodec | null> {
  for (const codec of ["aac", "opus"] as const) {
    if (await canEncodeAudio(codec, { bitrate: kbps * 1000 })) return codec;
  }
  return null;
}

export async function fit(
  file: File,
  source: MediaInfo,
  plan: Plan,
  settings: FitSettings,
  events: FitEvents = {},
): Promise<Fitted> {
  const { onProgress, onRetry, signal } = events;
  const planner = await loadPlanner();
  const target = plan.targetBytes ?? Infinity;
  const audio = source.hasAudio && plan.audio ? await audioCodec(plan.audioKbps) : null;
  const fps = plan.fpsCap ?? source.fps ?? 30;
  const placed = await placeOnGpu(source, plan, fps, settings, gpuTakes);
  plan = placed.plan;
  const { hardware, notes } = placed;

  // Large results go to disk, so a 1 GB limit doesn't hold a 1 GB file in memory.
  const folder = (plan.targetBytes ?? plan.expectedBytes) >= DISK_FROM_BYTES ? await resultsFolder() : null;
  const encoding = { ...settings, hardware };
  const quantizer = plan.targetBytes === null ? undefined : settings.quantizer;
  const tried = await tryToFit({
    videoKbps: plan.videoKbps,
    quantizer,
    target,
    duration: plan.duration,
    planner,
    encode: (n, videoKbps, quantizer) =>
      encode(file, source, plan, fps, videoKbps, quantizer, audio, encoding, folder, (f) => onProgress?.(n, f), signal),
    onRetry,
    signal,
  });
  notes.push(...tried.notes);

  const gpu = hardware === "prefer-hardware";
  const { blob, drop } = tried.made;
  return { plan, fps, attempts: tried.attempts, blob, drop, under: tried.under, audio, hardware: gpu, notes };
}

/** One attempt's file, and how to delete it. */
interface Made {
  blob: Blob;
  drop: () => Promise<void>;
}

const keep = async () => {};

async function encode(
  file: File,
  source: MediaInfo,
  plan: Plan,
  fps: number,
  videoKbps: number,
  quantizer: number | undefined,
  audio: AudioCodec | null,
  settings: FitSettings,
  folder: FileSystemDirectoryHandle | null,
  onProgress: (fraction: number) => void,
  signal?: AbortSignal,
): Promise<Made> {
  signal?.throwIfAborted();
  const input = new Input({ source: new BlobSource(file), formats: ALL_FORMATS });
  // On disk, written as it is made, with the index at the end (`fastStart: false`)
  // so nothing is held back in memory; normal in-memory attempts put the index first.
  // CQ also streams in memory: its write events must arrive before finalization,
  // and canceling then bounds the buffer to about the target rather than the
  // arbitrarily large result a quantizer can produce.
  const disk = folder ? await newResult(folder) : null;
  const output = disk
    ? new Output({ format: new Mp4OutputFormat({ fastStart: false }), target: new StreamTarget(disk.writable, { chunked: true }) })
    : new Output({
        format: new Mp4OutputFormat({ fastStart: quantizer === undefined ? "in-memory" : false }),
        target: new BufferTarget(),
      });
  const ceiling = plan.targetBytes ?? Infinity;
  let cancelConversion: (() => void) | null = null;
  let cancellation: Promise<void> | null = null;
  let cancelForMiss = false;
  let written = 0;
  if (quantizer !== undefined) {
    output.target.on("write", ({ end }) => {
      written = Math.max(written, end);
      if (written > ceiling && !cancelForMiss) {
        cancelForMiss = true;
        cancelConversion?.();
      }
    });
  }
  let mixer: Mixer | null = null;
  let done = false;
  try {
    const picture = await input.getPrimaryVideoTrack();
    const { carried, others } = await sortSound(await input.getAudioTracks(), await input.getPrimaryAudioTrack());
    if (audio && settings.mixAudio) {
      const start = plan.trimmed ? plan.start : 0;
      if (others.length) mixer = new Mixer(others, start, start + plan.duration);
    }
    const width = plan.scaled ? plan.width : source.displayWidth;
    const height = plan.scaled ? plan.height : source.displayHeight;
    const colour = settings.toneMap && source.hdr && width && height
      ? { process: toOrdinaryColour(width, height), processedWidth: width, processedHeight: height }
      : {};
    const conversion = await Conversion.init({
      input,
      output,
      // Every other track is discarded below: "primary" could pick sound this browser can't decode.
      // shortcut: no spec covers this, only `sortSound`; check a clip with an unreadable track in lite-lab.html when Mediabunny is updated.
      tracks: "all",
      trim: plan.trimmed ? { start: plan.start, end: plan.start + plan.duration } : undefined,
      video: (track) => track.id !== picture?.id ? { discard: true } : {
        codec: MEDIABUNNY[settings.codec],
        forceTranscode: true,
        ...(plan.scaled ? { width: plan.width, height: plan.height, fit: "fill" as const } : {}),
        // Always set: without it the encoder is told no frame rate, assumes
        // about 30, and a 60 fps clip comes out near twice the size.
        frameRate: fps,
        quality: new Quality(
          quantizer === undefined
            ? { bitrate: videoKbps * 1000, bitrateMode: settings.bitrateMode }
            : { quantizer, bitrate: videoKbps * 1000, bitrateMode: settings.bitrateMode },
        ),
        hardwareAcceleration: settings.hardware,
        ...colour,
      },
      audio: (track) => audio && track.id === carried?.id
        ? {
            codec: audio,
            forceTranscode: true,
            quality: new Quality({ bitrate: plan.audioKbps * 1000 }),
            ...(mixer
              ? { numberOfChannels: 2, sampleRate: RATE, process: mixer.process, processedNumberOfChannels: 2, processedSampleRate: RATE }
              : {}),
          }
        : { discard: true },
      // Mediabunny copies the source's tags by default, its location among
      // them. A result carries none, as on the desktop (`command::NO_METADATA`).
      tags: {},
      showWarnings: false,
    });
    cancelConversion = () => {
      // Keep one handled promise: execute can finish before cancel closes the output.
      cancellation ??= conversion.cancel().catch(() => {});
    };
    // It copies each track's name and language too, and has no option for those.
    // shortcut: no spec covers this or `tags`, check a tagged clip in lite-lab.html when Mediabunny is updated.
    for (const track of output.tracks) {
      track.metadata.name = undefined;
      track.metadata.languageCode = undefined;
    }
    if (!conversion.isValid) {
      const reasons = conversion.discardedTracks.map((d) => `${d.track.type}: ${d.reason}`).join(", ");
      throw new Error(`This browser can't convert this file (${reasons}).`);
    }
    conversion.onProgress = onProgress;
    // The output can cross the ceiling while Conversion.init is still working.
    if (cancelForMiss) cancelConversion?.();
    const stop = () => void cancelConversion?.();
    signal?.addEventListener("abort", stop, { once: true });
    try {
      await conversion.execute();
    } catch (error) {
      // A user abort is never reclassified as a CQ miss.
      signal?.throwIfAborted();
      if (cancelForMiss) throw new ConstantQualityMiss(written);
      throw error;
    } finally {
      signal?.removeEventListener("abort", stop);
    }
    signal?.throwIfAborted();
    // If cancellation raced with finalization and execute completed, the
    // completed file's ordinary size check in tryToFit handles the miss.
    done = true;
    if (disk) return { blob: await disk.read(), drop: disk.drop };
    return { blob: new Blob([(output.target as BufferTarget).buffer!], { type: "video/mp4" }), drop: keep };
  } finally {
    // Cancel closes the output asynchronously; let that finish before cleanup.
    await cancellation;
    await mixer?.close().catch(() => {});
    input.dispose();
    // A canceled or failed attempt leaves no file behind.
    if (disk && !done) {
      await disk.writable.abort().catch(() => {});
      await disk.drop();
    }
  }
}

