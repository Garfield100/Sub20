// Mixing every sound track into one in Sub20 Lite, the way the desktop app
// does it (`command::audio_input` in the engine): each track made stereo (a
// mono microphone lands in the middle) and kept at its own time, all summed
// at full volume, then a limiter for the peaks the sum pushes over. OBS and
// the NVIDIA app can record the microphone on a track of its own, and keeping
// only the first track lost it.
//
// Every track is decoded and converted here, the first like the others, and
// the mix goes into the file beside Mediabunny's conversion of the picture.
// The conversion's `process` can't make it: that is called only while the
// first track has samples, so the others stopped when it did.

import { AudioSample, AudioSampleSink, EncodedPacketSink, type EncodedPacket, type InputAudioTrack } from "mediabunny";

/** The mix's sample rate. */
export const RATE = 48000;
/** The limiter's ceiling, as the desktop's `alimiter=limit=0.95`. */
const LIMIT = 0.95;
/** How fast the limiter lets go after a peak. */
const RELEASE_SECONDS = 0.05;
/**
 * How far a sound may be from its time before it is put right, as FFmpeg's
 * `aresample=async=1`: closer than this is rounding, and correcting it clicks.
 */
const SLACK_SECONDS = 0.1;

/**
 * Sorts a file's sound tracks by whether this browser can decode them; asking
 * one it can't (such as `apac`) for samples fails the whole job. `carried` is the one kept
 * when nothing is mixed: `primary`, Mediabunny's own pick, which doesn't look at
 * decoding, or else the first that can be read. `others` are mixed with it,
 * and `unreadable` are the places of the rest among all of them.
 */
export async function sortSound<T extends Pick<InputAudioTrack, "id" | "canDecode">>(tracks: T[], primary: T | null) {
  const can = await Promise.all(tracks.map((track) => track.canDecode()));
  const readable = tracks.filter((_, i) => can[i]);
  const carried = readable.find((track) => track.id === primary?.id) ?? readable[0] ?? null;
  return {
    carried,
    others: readable.filter((track) => track !== carried),
    unreadable: tracks.flatMap((_, i) => (can[i] ? [] : [i])),
  };
}

/** What reading a track at its own time needs of it. */
export interface Track {
  samples: Pick<AudioSampleSink, "samples">;
  packets: Pick<EncodedPacketSink, "getPacket" | "getFirstPacket" | "getNextPacket">;
}

export const toMix = (track: InputAudioTrack): Track => ({ samples: new AudioSampleSink(track), packets: new EncodedPacketSink(track) });

/**
 * How far the decoder is behind the packets' times once `next` follows `packet`, which played for `length`. Packets
 * that share one time are a block whose own times the file doesn't give (laced sound in some MKVs): that is no lead to
 * forget, or the step after them would look like a hole.
 */
function fallBehind(behind: number, packet: EncodedPacket, next: EncodedPacket, length: number): number {
  const now = behind + next.timestamp - packet.timestamp - length;
  return next.timestamp === packet.timestamp ? now : Math.max(0, now);
}

/**
 * A track's decoded samples, at the times its packets have. Chromium's decoder
 * counts time from the first packet it gets and takes no notice of a hole
 * (December 2026), so the packets are followed alongside, and decoding starts
 * again once holes, one or several small ones, have put it out of time.
 */
async function* inTime({ samples, packets }: Track, start: number, end: number): AsyncGenerator<AudioSample, void, unknown> {
  const only = { metadataOnly: true };
  let packet = (await packets.getPacket(start, only)) ?? (await packets.getFirstPacket(only));
  let from = start;
  while (from < end) {
    let hole: { after: number; until: number } | null = null;
    // How far the decoder's times have fallen behind the packets'.
    let behind = 0;
    for await (const sample of samples.samples(from, end)) {
      while (packet && !hole && packet.timestamp - behind <= sample.timestamp) {
        const next = await packets.getNextPacket(packet, only);
        const now = next ? fallBehind(behind, packet, next, sample.duration) : 0;
        if (next && now > SLACK_SECONDS) hole = { after: packet.timestamp - behind, until: next.timestamp };
        behind = now;
        packet = next;
      }
      // Later than the last packet before the hole, it is sound from after it.
      if (hole && sample.timestamp > hole.after + sample.duration / 2) {
        sample.close();
        break;
      }
      yield sample;
    }
    if (!hole) return;
    from = hole.until;
  }
}

/**
 * Whether enough of a track is missing between `start` and `end`, in one hole or several, for what follows to be
 * heard early unless it goes through `mix`. By the packets' times alone: in an MP4 the one before a hole is stated to
 * last through it. An MP4 lists them all in one place; an MKV or MPEG-TS is read through for them, 4 to 7 s for 3.8 GB
 * (December 2026).
 */
export async function hasHole({ samples, packets }: Track, start: number, end: number, signal?: AbortSignal): Promise<boolean> {
  // How long a packet plays: the longest of the first few, since some codecs vary it.
  let length = 0;
  let decoded = 0;
  for await (const sample of samples.samples(start, end)) {
    length = Math.max(length, sample.duration);
    sample.close();
    if (++decoded === 20) break;
  }
  const only = { metadataOnly: true };
  let packet = (await packets.getPacket(start, only)) ?? (await packets.getFirstPacket(only));
  let behind = 0;
  while (packet) {
    signal?.throwIfAborted();
    const next = await packets.getNextPacket(packet, only);
    if (!next || next.timestamp >= end) return false;
    behind = fallBehind(behind, packet, next, length);
    if (behind > SLACK_SECONDS) return true;
    packet = next;
  }
  return false;
}

/** A stretch of a track's sound, at the track's own rate. */
interface Piece {
  rate: number;
  left: Float32Array;
  right: Float32Array;
}

/**
 * A sample in stereo: mono in both, and 5.1's centre and surrounds folded in
 * at the levels Web Audio gives them.
 * shortcut: other layouts keep only their front left and right, fold them in if someone records quad or 7.1.
 */
function stereo(sample: AudioSample): Piece {
  const plane = (planeIndex: number) => {
    const data = new Float32Array(sample.numberOfFrames);
    sample.copyTo(data, { planeIndex, format: "f32-planar" });
    return data;
  };
  const left = plane(0);
  const right = sample.numberOfChannels > 1 ? plane(1) : left;
  if (sample.numberOfChannels === 6) {
    const [centre, backLeft, backRight] = [plane(2), plane(4), plane(5)];
    for (let i = 0; i < left.length; i++) {
      left[i] += Math.SQRT1_2 * (centre[i] + backLeft[i]);
      right[i] += Math.SQRT1_2 * (centre[i] + backRight[i]);
    }
  }
  return { rate: sample.sampleRate, left, right };
}

/** A track's sound from `start` on with nothing missing: silence until it begins, and across its holes. */
async function* unbroken(track: Track, start: number, end: number): AsyncGenerator<Piece, void, unknown> {
  let time = start;
  let begun = false;
  for await (const sample of inTime(track, start, end)) {
    const { timestamp } = sample;
    let piece: Piece;
    try {
      piece = stereo(sample);
    } finally {
      sample.close();
    }
    const { rate, left, right } = piece;
    let gap = Math.round((timestamp - time) * rate);
    // Half, so whatever `inTime` found is put right, though the two count a little differently.
    if (begun && Math.abs(gap) < (SLACK_SECONDS / 2) * rate) gap = 0;
    // A second at a time, so a track that begins an hour in doesn't fill the memory.
    for (let silent = gap; silent > 0; silent -= rate) {
      const none = new Float32Array(Math.min(silent, rate));
      yield { rate, left: none, right: none };
    }
    // The first sample can begin before the start.
    const skip = Math.max(0, -gap);
    if (skip >= left.length) continue;
    yield { rate, left: left.subarray(skip), right: right.subarray(skip) };
    begun = true;
    time += (gap + left.length) / rate;
  }
}

/** One track's sound at `RATE`, read ahead as the mix needs it. */
class Feed {
  #pieces: AsyncGenerator<Piece, void, unknown>;
  #rate = 0;
  /** Decoded frames at the track's own rate, not used yet. */
  #left: number[] = [];
  #right: number[] = [];
  /** Where the next output frame falls in `#left`/`#right`, in the track's own frames. */
  #position = 0;
  #ended = false;

  constructor(track: Track, start: number, end: number) {
    this.#pieces = unbroken(track, start, end);
  }

  /** Adds the next frames to `left` and `right`, and returns how many it had: fewer than fit once the track ends. */
  async addTo(left: Float32Array, right: Float32Array): Promise<number> {
    let i = 0;
    for (; i < left.length; i++) {
      const at = this.#position;
      const whole = Math.floor(at);
      while (whole + 1 >= this.#left.length && !this.#ended) await this.#read();
      if (whole >= this.#left.length) break; // The track is over.
      const next = Math.min(whole + 1, this.#left.length - 1);
      const t = at - whole;
      left[i] += this.#left[whole] * (1 - t) + this.#left[next] * t;
      right[i] += this.#right[whole] * (1 - t) + this.#right[next] * t;
      this.#position += this.#rate / RATE;
    }
    // Drop what is behind us, keeping the frame the next read interpolates from.
    const used = Math.max(0, Math.floor(this.#position) - 1);
    if (used > 4096) {
      this.#left.splice(0, used);
      this.#right.splice(0, used);
      this.#position -= used;
    }
    return i;
  }

  async #read() {
    const next = await this.#pieces.next();
    if (next.done) {
      this.#ended = true;
      return;
    }
    const { rate, left, right } = next.value;
    this.#rate ||= rate;
    for (let i = 0; i < left.length; i++) {
      this.#left.push(left[i]);
      this.#right.push(right[i]);
    }
  }

  async close() {
    await this.#pieces.return();
  }
}

/** Pulls the gain down at once when a peak would pass `LIMIT`, and lets it back up slowly. */
function limiter() {
  const release = 1 - Math.exp(-1 / (RELEASE_SECONDS * RATE));
  let gain = 1;
  return (left: Float32Array, right: Float32Array) => {
    for (let i = 0; i < left.length; i++) {
      const peak = Math.max(Math.abs(left[i]), Math.abs(right[i]));
      if (peak * gain > LIMIT) gain = LIMIT / peak;
      left[i] *= gain;
      right[i] *= gain;
      gain += (1 - gain) * release;
    }
  };
}

/**
 * What the tracks play between `start` and `end` as one, stereo at `RATE`, in
 * samples of a second counted from 0. It is over when the last track is.
 */
export async function* mix(tracks: Track[], start: number, end: number): AsyncGenerator<AudioSample, void, unknown> {
  const feeds = tracks.map((track) => new Feed(track, start, end));
  const limit = limiter();
  const frames = Math.round((end - start) * RATE);
  try {
    for (let done = 0; done < frames; done += RATE) {
      const left = new Float32Array(Math.min(RATE, frames - done));
      const right = new Float32Array(left.length);
      let heard = 0;
      for (const feed of feeds) heard = Math.max(heard, await feed.addTo(left, right));
      if (heard === 0) return;
      limit(left, right);
      const data = new Float32Array(heard * 2);
      data.set(left.subarray(0, heard));
      data.set(right.subarray(0, heard), heard);
      yield new AudioSample({ data, format: "f32-planar", numberOfChannels: 2, sampleRate: RATE, timestamp: done / RATE });
    }
  } finally {
    await Promise.all(feeds.map((feed) => feed.close()));
  }
}
