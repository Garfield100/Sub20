//! The data that describes a compression job and what it reports back.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::encoders::Codec;

pub type JobId = String;

/// Smallest value accepted for the shared constant-quality scale. Zero is
/// encoder-specific: it can mean lossless, unset, or automatic.
pub const MIN_CQ: u32 = 1;
/// Largest value accepted for the shared constant-quality scale.
pub const MAX_CQ: u32 = 51;
/// Slider value used when a profile has no saved constant-quality value.
pub const DEFAULT_CQ: u32 = 20;

/// Keep only the part of the video between `start` and `end` (seconds).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trim {
    pub start: f64,
    pub end: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AudioChoice {
    Opus,
    Aac,
    /// Drop the audio track.
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Container {
    Mp4,
    Mkv,
}

/// Speed against quality. `P1` is fastest, `P7` slowest; `Max` adds a second
/// pass on CPU encoders in the normal size-targeted path and uses the slowest
/// preset everywhere. An optional CQ first attempt is always single-pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Effort {
    P1,
    P2,
    P3,
    P4,
    P5,
    P6,
    P7,
    Max,
}

impl Effort {
    /// 0 for `P1` up to 7 for `Max`.
    pub fn index(self) -> usize {
        self as usize
    }
}

/// NVENC tuning. Ignored by every other encoder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tune {
    Hq,
    Ll,
    Ull,
    Lossless,
}

impl Tune {
    pub fn id(self) -> &'static str {
        match self {
            Tune::Hq => "hq",
            Tune::Ll => "ll",
            Tune::Ull => "ull",
            Tune::Lossless => "lossless",
        }
    }
}

/// Everything the user can choose about how a video is compressed. This is
/// also what a saved profile stores.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EncodeOptions {
    /// Size limit for the finished file, in MB (1 MB = 1024 × 1024 bytes).
    pub target_mb: f64,
    /// When set, encode the video at this bitrate and ignore `target_mb`.
    pub video_kbps: Option<f64>,
    /// Try this constant-quality value first when a size target is set.
    /// Lower values mean higher quality, on a shared 1–51 scale. The attempt
    /// stops at the target, or at the source-capped plan's lower expected size,
    /// and a miss falls back to the normal bitrate planner. `None` keeps the
    /// original size-targeted behavior; fixed-bitrate and audio-only jobs
    /// ignore this setting.
    pub cq: Option<u32>,
    /// Slider value retained while `cq` is `None`, so switching the attempt
    /// off does not forget the chosen quality. The engine reads `cq`, not this.
    pub cq_value: u32,
    pub codec: Codec,
    /// A specific FFmpeg encoder. `None` picks the best one that works.
    pub encoder: Option<String>,
    pub audio: AudioChoice,
    pub audio_kbps: u32,
    pub effort: Effort,
    pub tune: Tune,
    pub container: Container,
    /// Let the planner lower the resolution when the bitrate is too thin.
    pub auto_resolution: bool,
    /// Auto resolution never goes below this (short side, pixels).
    pub min_auto_height: u32,
    /// Manual limit on the shorter side ("720p"), used when
    /// `auto_resolution` is off. Works the same for portrait and landscape.
    pub max_short_side: Option<u32>,
    /// Manual limits on each side, used when `auto_resolution` is off.
    pub max_width: Option<u32>,
    pub max_height: Option<u32>,
    /// Cap the frame rate. Slower sources are left alone.
    pub max_fps: Option<f64>,
    /// Write only the audio track (`.m4a` or `.opus`).
    pub audio_only: bool,
    /// Fragmented MP4: no finalize step at the end, slightly less compatible.
    pub fast_finalize: bool,
    /// Ask the GPU to decode the source too.
    pub hardware_decode: bool,
    /// Mix every audio track into one stereo track. OBS and the NVIDIA app
    /// can record the microphone on a track of its own, and keeping only the
    /// first would lose it. Off: the first track only.
    pub mix_audio: bool,
}

impl Default for EncodeOptions {
    fn default() -> Self {
        EncodeOptions {
            target_mb: crate::settings::DEFAULT_TARGET_MB,
            video_kbps: None,
            cq: None,
            cq_value: DEFAULT_CQ,
            codec: Codec::H264,
            encoder: None,
            // AAC: the default container is MP4, where Opus would be swapped out anyway.
            audio: AudioChoice::Aac,
            audio_kbps: 128,
            effort: Effort::P4,
            tune: Tune::Hq,
            container: Container::Mp4,
            auto_resolution: true,
            min_auto_height: 240,
            max_short_side: None,
            max_width: None,
            max_height: None,
            max_fps: None,
            audio_only: false,
            fast_finalize: false,
            hardware_decode: false,
            mix_audio: true,
        }
    }
}

/// Who asked for the job.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    #[default]
    Manual,
    Watch,
}

/// One video to compress.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobSpec {
    pub input: PathBuf,
    #[serde(default)]
    pub trim: Option<Trim>,
    pub options: EncodeOptions,
    /// Where the result goes. `None` puts it next to the source.
    #[serde(default)]
    pub output_dir: Option<PathBuf>,
    /// What to call the result, as typed; `None` uses `name-20mb`. Cleaned
    /// with `output::clean_name`.
    #[serde(default)]
    pub output_name: Option<String>,
    /// Put the result in place of the source, which goes to the Recycle Bin.
    #[serde(default)]
    pub replace_original: bool,
    #[serde(default)]
    pub origin: Origin,
}

/// One of the two kinds of track a result has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Track {
    Picture,
    Sound,
}

/// A track that ends before the rest of the result does.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stopped {
    pub track: Track,
    /// Seconds into the result.
    pub at: f64,
}

/// What a finished job produced.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobResult {
    pub output: PathBuf,
    pub size_bytes: u64,
    pub original_bytes: u64,
    /// Length of the result in seconds (after trimming).
    pub duration: f64,
    /// The length it was to have, when the source gave out clearly before it or
    /// the result has no picture at all: it is saved, and the original kept
    /// whatever the settings say. Also set on one as long as planned, without
    /// `stopped`, when the trim begins in a gap of the picture, so that it may
    /// begin with a later one.
    #[serde(default)]
    pub short_of: Option<f64>,
    /// Set with `short_of` when the result is as long as planned and only one
    /// of its tracks gave out: the picture under its sound, or the sound.
    #[serde(default)]
    pub stopped: Option<Stopped>,
    pub width: u32,
    pub height: u32,
    pub video_kbps: u32,
    pub audio_kbps: u32,
    /// The FFmpeg encoder that produced the file.
    pub encoder: String,
    pub hardware: bool,
    /// The encoder first tried, when a fallback happened.
    pub fell_back_from: Option<String>,
    /// How many full encodes it took (1 unless the file came out too big).
    pub attempts: u32,
    pub elapsed_seconds: f64,
    /// `None` in fixed-bitrate mode.
    pub target_mb: Option<f64>,
    /// The source went to the Recycle Bin and this file took its place.
    #[serde(default)]
    pub replaced_original: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Analyzing,
    /// First pass of a two-pass encode.
    Analysis,
    Encoding,
    Finalizing,
}

/// Progress and lifecycle messages, sent to the UI as they happen.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum JobEvent {
    Queued {
        id: JobId,
        input: PathBuf,
        origin: Origin,
    },
    Started {
        id: JobId,
        encoder: String,
        hardware: bool,
        video_kbps: u32,
        width: u32,
        height: u32,
    },
    Progress {
        id: JobId,
        phase: Phase,
        /// 0–100 for the current attempt. Starts over when a `Retry` happens.
        percent: f64,
        /// Encoding speed relative to real time.
        speed: Option<f64>,
        eta_seconds: Option<f64>,
        out_bytes: u64,
    },
    Log {
        id: JobId,
        line: String,
    },
    /// A hardware encoder failed and the job continues on another one.
    Fallback {
        id: JobId,
        from: String,
        to: String,
        reason: String,
    },
    /// The file came out over the limit and is being encoded again.
    Retry {
        id: JobId,
        attempt: u32,
        over_percent: f64,
        video_kbps: u32,
    },
    Done {
        id: JobId,
        result: JobResult,
    },
    Failed {
        id: JobId,
        error: String,
    },
    Canceled {
        id: JobId,
    },
}

impl JobEvent {
    pub fn id(&self) -> &str {
        match self {
            JobEvent::Queued { id, .. }
            | JobEvent::Started { id, .. }
            | JobEvent::Progress { id, .. }
            | JobEvent::Log { id, .. }
            | JobEvent::Fallback { id, .. }
            | JobEvent::Retry { id, .. }
            | JobEvent::Done { id, .. }
            | JobEvent::Failed { id, .. }
            | JobEvent::Canceled { id } => id,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// `src/lib/types.ts` mirrors these by hand: the event's tag and camelCase fields are what it reads.
    #[test]
    fn events_serialize_as_the_window_reads_them() {
        let progress = JobEvent::Progress {
            id: "a".into(),
            phase: Phase::Encoding,
            percent: 50.0,
            speed: None,
            eta_seconds: Some(3.0),
            out_bytes: 7,
        };
        assert_eq!(
            serde_json::to_value(&progress).unwrap(),
            json!({ "type": "progress", "id": "a", "phase": "encoding", "percent": 50.0, "speed": null, "etaSeconds": 3.0, "outBytes": 7 })
        );
        let queued = JobEvent::Queued { id: "b".into(), input: "/v/clip.mp4".into(), origin: Origin::Watch };
        assert_eq!(
            serde_json::to_value(&queued).unwrap(),
            json!({ "type": "queued", "id": "b", "input": "/v/clip.mp4", "origin": "watch" })
        );
        let retry = JobEvent::Retry { id: "c".into(), attempt: 2, over_percent: 4.5, video_kbps: 900 };
        assert_eq!(
            serde_json::to_value(&retry).unwrap(),
            json!({ "type": "retry", "id": "c", "attempt": 2, "overPercent": 4.5, "videoKbps": 900 })
        );
        assert_eq!(
            serde_json::to_value(JobEvent::Canceled { id: "d".into() }).unwrap(),
            json!({ "type": "canceled", "id": "d" })
        );
        let done = JobEvent::Done {
            id: "e".into(),
            result: JobResult {
                output: "/v/clip-20mb.mp4".into(),
                size_bytes: 1,
                original_bytes: 2,
                duration: 3.0,
                width: 4,
                height: 5,
                video_kbps: 6,
                audio_kbps: 7,
                encoder: "libx264".into(),
                hardware: false,
                fell_back_from: Some("h264_nvenc".into()),
                attempts: 2,
                elapsed_seconds: 8.0,
                target_mb: Some(20.0),
                replaced_original: false,
                short_of: Some(9.0),
                stopped: Some(Stopped { track: Track::Picture, at: 1.5 }),
            },
        };
        assert_eq!(
            serde_json::to_value(&done).unwrap(),
            json!({ "type": "done", "id": "e", "result": {
                "output": "/v/clip-20mb.mp4", "sizeBytes": 1, "originalBytes": 2, "duration": 3.0, "width": 4, "height": 5,
                "videoKbps": 6, "audioKbps": 7, "encoder": "libx264", "hardware": false, "fellBackFrom": "h264_nvenc",
                "attempts": 2, "elapsedSeconds": 8.0, "targetMb": 20.0, "replacedOriginal": false,
                "shortOf": 9.0, "stopped": { "track": "picture", "at": 1.5 },
            } })
        );
    }

    /// Profiles and the last options are saved as JSON: an older file, missing newer fields, still loads.
    #[test]
    fn saved_options_missing_fields_take_the_defaults() {
        assert_eq!(serde_json::from_value::<EncodeOptions>(json!({})).unwrap(), EncodeOptions::default());
        let old: EncodeOptions =
            serde_json::from_value(json!({ "codec": "hevc", "effort": "p5", "targetMb": 50.0 })).unwrap();
        assert_eq!((old.codec, old.effort, old.target_mb), (Codec::Hevc, Effort::P5, 50.0));
        assert!(old.mix_audio, "a profile from before mixing gets it on");
        assert_eq!(old.audio, EncodeOptions::default().audio);
        assert_eq!(old.cq, None, "an old profile keeps the original size-targeted behavior");
        assert_eq!(old.cq_value, DEFAULT_CQ, "an old profile gets the slider default");
    }

    #[test]
    fn effort_and_tune_keep_their_order_and_names() {
        // `index` picks from per-effort preset tables, slowest last.
        let all = [Effort::P1, Effort::P2, Effort::P3, Effort::P4, Effort::P5, Effort::P6, Effort::P7, Effort::Max];
        assert_eq!(all.map(Effort::index), [0, 1, 2, 3, 4, 5, 6, 7]);
        // FFmpeg's `-tune` takes the same words the settings file stores.
        for tune in [Tune::Hq, Tune::Ll, Tune::Ull, Tune::Lossless] {
            assert_eq!(serde_json::to_value(tune).unwrap(), json!(tune.id()));
        }
    }
}
