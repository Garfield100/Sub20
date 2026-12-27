//! Turning "fit this in N MB" into numbers FFmpeg understands.
//!
//! Everything here is pure arithmetic, so the UI can call it on every drag of
//! a trim handle to show what the result will look like.

use serde::{Deserialize, Serialize};

use crate::encoders::{Codec, Encoder};
use crate::error::{Error, Result};
use crate::job::{AudioChoice, Container, EncodeOptions, Trim, MAX_CQ, MIN_CQ};
use crate::probe::MediaInfo;
use crate::timecode;

/// Kilobits in one MB of target size. Using 8192 instead of the exact 8388.6
/// keeps about 2.3% back for container overhead.
const KBIT_PER_MB: f64 = 8192.0;

/// Below this the picture falls apart no matter the encoder.
pub const MIN_VIDEO_KBPS: f64 = 24.0;

/// How many times a too-large result is encoded again.
pub const SIZE_RETRIES: u32 = 2;

/// Short-side heights the automatic resolution steps through.
const LADDER: [u32; 7] = [2160, 1440, 1080, 720, 480, 360, 240];

/// Weighted kbps per megapixel (see `density`) that looks sharp.
const DENSITY_SHARP: f64 = 1400.0;
/// The same, that looks good.
const DENSITY_OK: f64 = 550.0;
/// Under this the picture looks rough.
const DENSITY_FLOOR: f64 = 220.0;

/// The audio track that will be written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AudioCodec {
    Opus,
    Aac,
}

impl AudioCodec {
    pub fn encoder(self) -> &'static str {
        match self {
            AudioCodec::Opus => "libopus",
            AudioCodec::Aac => "aac",
        }
    }
}

/// How the result is expected to look, best first (so `max` is the worse).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Quality {
    Sharp,
    Good,
    Soft,
    Rough,
}

/// The decisions for one encode.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    /// Where the kept part starts, in seconds.
    pub start: f64,
    /// Length of the kept part, in seconds.
    pub duration: f64,
    pub trimmed: bool,
    /// Size the result should come in under. `None` in fixed-bitrate mode.
    pub target_bytes: Option<u64>,
    pub video_kbps: u32,
    pub audio: Option<AudioCodec>,
    pub audio_kbps: u32,
    /// Output picture size, as displayed. Zero when the source size is unknown.
    pub width: u32,
    pub height: u32,
    /// True when the picture is scaled (or nudged to even dimensions).
    pub scaled: bool,
    /// Output frame rate limit, only set when the source is faster.
    pub fps_cap: Option<f64>,
    pub quality: Quality,
    /// Size the result is expected to have, in bytes.
    pub expected_bytes: u64,
    /// Plain-language notes about adjustments, shown in the job log.
    pub notes: Vec<String>,
}

/// `(total, video)` bitrate in kbps for a target size.
pub fn bitrates(target_mb: f64, duration: f64, audio_kbps: f64) -> (f64, f64) {
    if duration <= 0.0 {
        return (0.0, 0.0);
    }
    let total = target_mb * KBIT_PER_MB / duration;
    (total, (total - audio_kbps).max(0.0))
}

/// Validates a trim against the source and returns `(start, duration)`.
pub fn trim_window(source_duration: f64, trim: Option<Trim>) -> Result<(f64, f64, bool)> {
    let Some(trim) = trim else {
        return Ok((0.0, source_duration, false));
    };
    if !trim.start.is_finite() || trim.start < 0.0 {
        return Err(Error::BadTrim("the start must be zero or later".into()));
    }
    if !trim.end.is_finite() || trim.end <= trim.start {
        return Err(Error::BadTrim("the end must come after the start".into()));
    }
    if source_duration > 0.0 && trim.start >= source_duration {
        return Err(Error::BadTrim("the start is past the end of the video".into()));
    }
    let end = if source_duration > 0.0 { trim.end.min(source_duration) } else { trim.end };
    let duration = end - trim.start;
    // A trim that keeps everything (within a frame or so) is no trim.
    let whole = trim.start < 0.02 && source_duration > 0.0 && (source_duration - end) < 0.02;
    Ok((trim.start, duration, !whole))
}

fn bytes_of(kbps: u32, duration: f64) -> u64 {
    (f64::from(kbps) * 1000.0 / 8.0 * duration) as u64
}

fn even(value: f64) -> u32 {
    (((value / 2.0).floor() as u32) * 2).max(2)
}

/// How much more a codec does with the same bits than H.264.
fn efficiency(codec: Codec) -> f64 {
    match codec {
        Codec::H264 => 1.0,
        Codec::Hevc => 1.5,
        Codec::Av1 => 1.8,
    }
}

/// kbps per megapixel, weighted the way the eye sees it: newer codecs do
/// more with the same bits, and higher frame rates need more. The resolution
/// choice and the quality verdict both use this, so they cannot disagree.
fn density(codec: Codec, video_kbps: f64, width: u32, height: u32, fps: f64) -> f64 {
    let efficiency = efficiency(codec);
    let motion = (fps / 30.0).clamp(0.8, 2.0).sqrt();
    let megapixels = f64::from(width) * f64::from(height) / 1_000_000.0;
    video_kbps * efficiency / (megapixels * motion)
}

/// Picks the short-side height to encode at, or `None` to keep the source
/// size: the size whose result will look best, judged by `rate` (which
/// weighs both how well the bits feed the pixels and how far the picture
/// was shrunk). Ties go to the larger picture, except when every choice
/// looks rough: then fewer pixels at least hold together.
///
/// Because each size's verdict only improves with more bitrate, so does the
/// best one: a shorter trim or a larger limit never looks worse (sharp may
/// give way to good as the picture grows)
/// (`shorter_trims_never_look_worse`).
pub fn auto_short_side(width: u32, height: u32, video_kbps: f64, codec: Codec, fps: f64, min_side: u32) -> Option<u32> {
    auto_short_side_within(width, height, video_kbps, codec, fps, min_side, None)
}

/// `auto_short_side` among the sizes no larger than `most` (short side),
/// the largest the encoder takes. With every rung above the floor too large,
/// the largest it takes.
fn auto_short_side_within(
    width: u32,
    height: u32,
    video_kbps: f64,
    codec: Codec,
    fps: f64,
    min_side: u32,
    most: Option<u32>,
) -> Option<u32> {
    if width == 0 || height == 0 {
        return None;
    }
    let short = width.min(height);
    let most = most.unwrap_or(u32::MAX);
    let floor = LADDER.iter().rev().copied().find(|r| *r >= min_side).unwrap_or(LADDER[0]);
    // The source, then the rungs below it and not under the floor, largest first.
    let mut sizes: Vec<u32> = (short <= most).then_some(short).into_iter().collect();
    sizes.extend(LADDER.iter().copied().filter(|r| *r < short && *r >= floor.min(short) && *r <= most));
    if sizes.is_empty() {
        sizes.extend(LADDER.iter().copied().find(|r| *r < short && *r <= most));
    }
    let verdict = |side: u32| {
        let (w, h) = if side == short { (width, height) } else { scale_to_short_side(width, height, side) };
        rate(codec, video_kbps, w, h, fps, side != short)
    };
    // Good is good enough: a larger good picture beats a smaller sharp one.
    let verdict = |side: u32| verdict(side).max(Quality::Good);
    let best = sizes.iter().map(|s| verdict(*s)).min()?;
    let mut matching = sizes.into_iter().filter(|s| verdict(*s) == best);
    let side = if best == Quality::Rough { matching.next_back() } else { matching.next() }?;
    (side < short).then_some(side)
}

fn scale_to_short_side(width: u32, height: u32, side: u32) -> (u32, u32) {
    let ratio = f64::from(side) / f64::from(width.min(height));
    (even(f64::from(width) * ratio), even(f64::from(height) * ratio))
}

fn scale_to_limits(width: u32, height: u32, max_w: Option<u32>, max_h: Option<u32>) -> (u32, u32) {
    let mut ratio: f64 = 1.0;
    if let Some(w) = max_w.filter(|w| *w > 0) {
        ratio = ratio.min(f64::from(w) / f64::from(width));
    }
    if let Some(h) = max_h.filter(|h| *h > 0) {
        ratio = ratio.min(f64::from(h) / f64::from(height));
    }
    if ratio >= 1.0 {
        (width, height)
    } else {
        (even(f64::from(width) * ratio), even(f64::from(height) * ratio))
    }
}

/// How the result will look. `scaled` says the picture was shrunk to fit:
/// below 720p it looks small however well fed, so the verdict is capped.
fn rate(codec: Codec, video_kbps: f64, width: u32, height: u32, fps: f64, scaled: bool) -> Quality {
    if width == 0 || height == 0 {
        return Quality::Good;
    }
    let density = density(codec, video_kbps, width, height, fps);
    let by_bits = if density >= DENSITY_SHARP {
        Quality::Sharp
    } else if density >= DENSITY_OK {
        Quality::Good
    } else if density >= DENSITY_FLOOR {
        Quality::Soft
    } else {
        Quality::Rough
    };
    let short = width.min(height);
    let by_size = match (scaled, short) {
        (true, s) if s < 480 => Quality::Rough,
        (true, s) if s < 720 => Quality::Soft,
        _ => Quality::Sharp,
    };
    by_bits.max(by_size)
}

/// Lowest bitrate each audio codec is still listenable at.
fn audio_floor(codec: AudioCodec) -> u32 {
    match codec {
        AudioCodec::Opus => 24,
        AudioCodec::Aac => 48,
    }
}

/// Works out bitrates, resolution and frame rate for one job.
pub fn plan(info: &MediaInfo, trim: Option<Trim>, options: &EncodeOptions) -> Result<Plan> {
    plan_within(info, trim, options, None)
}

/// `plan` for an encoder that takes a short side of at most `most` pixels at
/// the clip's frame rate. Sub20 Lite asks the browser's GPU encoder first
/// (1440p60 can be refused where 1440p30 is taken), so the size and verdict
/// shown are those of the encode that will run. FFmpeg's encoders have no
/// such limit worth asking about, so the desktop passes `None`.
pub fn plan_within(info: &MediaInfo, trim: Option<Trim>, options: &EncodeOptions, most: Option<u32>) -> Result<Plan> {
    let (start, duration, trimmed) = trim_window(info.duration, trim)?;
    if duration <= 0.0 {
        return Err(Error::Invalid("the video has no readable length".into()));
    }
    let mut notes = Vec::new();

    // Audio: what codec, if any.
    let audio = match options.audio {
        _ if !info.has_audio => None,
        AudioChoice::None if !options.audio_only => None,
        AudioChoice::Opus if options.audio_only => Some(AudioCodec::Opus),
        AudioChoice::Opus if options.container == Container::Mp4 => {
            notes.push("MP4 plays most reliably with AAC, so the audio is AAC instead of Opus.".into());
            Some(AudioCodec::Aac)
        }
        AudioChoice::Opus => Some(AudioCodec::Opus),
        AudioChoice::Aac | AudioChoice::None => Some(AudioCodec::Aac),
    };
    let unreadable = info.unreadable_audio.len() as u32;
    if unreadable > 0 && (options.audio_only || options.audio != AudioChoice::None) {
        notes.push(if info.has_audio {
            format!(
                "Left out: {unreadable} of the {} sound tracks, which Sub20 can't read.",
                info.audio_tracks + unreadable
            )
        } else {
            "Sub20 can't read this video's sound, so the result has none.".into()
        });
    }
    if audio.is_some() && info.audio_tracks > 1 {
        notes.push(if options.mix_audio {
            format!("The {} sound tracks are mixed into one.", info.audio_tracks)
        } else {
            format!("Only the first of {} sound tracks is kept.", info.audio_tracks)
        });
    }

    if options.audio_only {
        let Some(codec) = audio else {
            return Err(Error::Invalid(if unreadable > 0 {
                "Sub20 can't read this video's sound, so there is none to save".into()
            } else {
                "this video has no audio track to extract".into()
            }));
        };
        let audio_kbps = options.audio_kbps.clamp(audio_floor(codec).max(64), 512);
        return Ok(Plan {
            start,
            duration,
            trimmed,
            target_bytes: None,
            video_kbps: 0,
            audio: Some(codec),
            audio_kbps,
            width: 0,
            height: 0,
            scaled: false,
            fps_cap: None,
            quality: Quality::Good,
            expected_bytes: bytes_of(audio_kbps, duration),
            notes,
        });
    }
    if !info.has_video {
        return Err(Error::Invalid("this file has no video track".into()));
    }

    // Bitrates.
    let fixed = options.video_kbps.filter(|k| *k > 0.0);
    if fixed.is_none() && options.cq.is_some_and(|quality| !(MIN_CQ..=MAX_CQ).contains(&quality)) {
        return Err(Error::Invalid(format!("constant quality must be between {MIN_CQ} and {MAX_CQ}")));
    }
    let mut audio_kbps = if audio.is_some() { options.audio_kbps.clamp(16, 512) } else { 0 };
    let (video_kbps, target_bytes) = match fixed {
        Some(kbps) => (kbps, None),
        None => {
            if !(options.target_mb.is_finite() && options.target_mb > 0.0) {
                return Err(Error::Invalid("the target size must be more than zero".into()));
            }
            let (total, _) = bitrates(options.target_mb, duration, 0.0);
            if let Some(codec) = audio {
                // Audio may take at most a third of a tight budget.
                let ceiling = total * 0.34;
                if f64::from(audio_kbps) > ceiling {
                    let lowered = [256, 192, 160, 128, 96, 64, 48, 32, 24]
                        .into_iter()
                        .find(|step| f64::from(*step) <= ceiling && *step < audio_kbps)
                        .unwrap_or(0)
                        .max(audio_floor(codec));
                    if lowered < audio_kbps {
                        notes.push(format!(
                            "Audio lowered from {audio_kbps} to {lowered} kbps to leave room for the picture."
                        ));
                        audio_kbps = lowered;
                    }
                }
            }
            let video = total - f64::from(audio_kbps);
            if video < MIN_VIDEO_KBPS {
                // The longest stretch that still fits, rounded down so it's a promise.
                let fits = options.target_mb * KBIT_PER_MB / (MIN_VIDEO_KBPS + f64::from(audio_kbps));
                let fits = if fits >= 90.0 { (fits / 60.0).floor() * 60.0 } else { fits.floor() };
                return Err(Error::Invalid(format!(
                    "{} MB is too small for {} of video: it holds {} at most. Trim it shorter or raise the size.",
                    trim_number(options.target_mb),
                    timecode::spoken(duration),
                    timecode::spoken(fits)
                )));
            }
            (video, Some((options.target_mb * 1024.0 * 1024.0) as u64))
        }
    };

    // Frame rate. Before the picture size, which depends on it.
    let fps_cap = match (options.max_fps.filter(|f| *f > 0.0), info.fps) {
        (Some(cap), Some(source)) if source > cap + 0.01 => {
            notes.push(format!("Frame rate capped at {cap} fps (source is {source:.2})."));
            Some(cap)
        }
        _ => None,
    };
    let fps = fps_cap.or(info.fps).unwrap_or(30.0);

    // Whole kbps from here on, so the size is chosen with the same number
    // the verdict is given with.
    let video_kbps = video_kbps.round().max(1.0) as u32;

    // Picture size.
    let (src_w, src_h) = (info.display_width, info.display_height);
    let (mut width, mut height) = (src_w, src_h);
    if src_w > 0 && src_h > 0 {
        let held =
            |side: u32| format!("Resolution lowered to {side}p: the encoder here takes no more at {fps:.0} fps.");
        if options.auto_resolution {
            let kbps = f64::from(video_kbps);
            let free = auto_short_side(src_w, src_h, kbps, options.codec, fps, options.min_auto_height);
            let chosen = auto_short_side_within(src_w, src_h, kbps, options.codec, fps, options.min_auto_height, most);
            if let Some(side) = chosen {
                (width, height) = scale_to_short_side(src_w, src_h, side);
                notes.push(if chosen == free {
                    format!("Resolution lowered to {width}×{height} so the bitrate is not spread too thin.")
                } else {
                    held(side)
                });
            }
        } else {
            if let Some(side) = options.max_short_side.filter(|s| *s >= 16 && *s < src_w.min(src_h)) {
                (width, height) = scale_to_short_side(src_w, src_h, side);
            }
            (width, height) = scale_to_limits(width, height, options.max_width, options.max_height);
            if let Some(side) = most.filter(|m| *m >= 16 && *m < width.min(height)) {
                (width, height) = scale_to_short_side(width, height, side);
                notes.push(held(side));
            }
        }
        // 4:2:0 encoders need even dimensions.
        if (width, height) == (src_w, src_h) && (src_w % 2 == 1 || src_h % 2 == 1) {
            (width, height) = (even(f64::from(src_w)), even(f64::from(src_h)));
        }
    }
    let scaled = (width, height) != (src_w, src_h);

    let expected_bytes = match target_bytes {
        Some(bytes) => bytes,
        None => bytes_of(video_kbps + audio_kbps, duration),
    };
    Ok(Plan {
        start,
        duration,
        trimmed,
        target_bytes,
        video_kbps,
        audio,
        audio_kbps,
        width,
        height,
        scaled,
        fps_cap,
        quality: rate(options.codec, f64::from(video_kbps), width, height, fps, scaled),
        expected_bytes,
        notes,
    })
}

/// How far under the planned video bitrate an encoder's first try aims, as
/// a share. NVENC's HEVC and AV1 land over the target on most first tries
/// (20 and 19 of 26, upper quartiles 105.0 and 105.7% of the target;
/// `record.md`, "First tries per encoder"), so most jobs encoded twice. 7%
/// off the video, about nine tenths of the file, brings the upper quartile
/// under. On the CPU, libx264 missed only one recording, by 2.7 to 3.5%,
/// which 4% brings under; libx265 missed that recording by about 6%, which
/// no small margin fixes, and two cases by 0.1%, with six more between
/// 99.0 and 99.9%, which 3% puts clear of the line. SVT-AV1 missed none of
/// 26. The plan, its verdict and the retries are unchanged.
///
/// NVENC's H.264 lands near its target on a long clip and runs over on a short
/// one, trimmed or whole, by about the same half second of video however long
/// the clip is. Aiming 0.6 s of video under took clips under 30 s from 193
/// misses to 66 in 304 first tries (`record.md`, "First tries on short
/// clips"). From 30 s on it would cost whole clips up to 2% of their size, so
/// there it aims at the plan.
// shortcut: measured single-pass on NVENC and the CPU encoders of one machine; Quick Sync, AMF, Media Foundation and VAAPI, and two-pass Max (the engine skips the aim there), aim at the plan until they are measured. h264_nvenc's was measured at the default effort, on clips of 3 to 21 s.
pub fn first_aim_margin(encoder: &str, seconds: f64) -> f64 {
    match encoder {
        "h264_nvenc" if seconds < 30.0 => (0.6 / seconds).min(0.2),
        "hevc_nvenc" | "av1_nvenc" => 0.07,
        "libx264" => 0.04,
        "libx265" => 0.03,
        _ => 0.0,
    }
}

/// The video bitrate an encoder's first try aims at, for a size target and a
/// result of `seconds`.
pub fn first_aim(encoder: &str, video_kbps: u32, seconds: f64) -> u32 {
    (f64::from(video_kbps) * (1.0 - first_aim_margin(encoder, seconds))).round().max(1.0) as u32
}

/// How many times the source's bitrate an encoder needs in the same codec
/// for a picture within 2 VMAF points of the one that fills the limit, on
/// the worst clip measured (`record.md`, "A clip that already fits"). The
/// CPU encoders at Sub20's default effort need more than NVENC.
// shortcut: measured on NVENC and the CPU encoders of one machine; Quick Sync, AMF, Media Foundation and VAAPI get the larger figure until they are measured.
fn source_headroom(encoder: &str) -> f64 {
    match encoder {
        "h264_nvenc" | "hevc_nvenc" | "av1_nvenc" => 1.5,
        _ => 2.5,
    }
}

/// More headroom for a trimmed clip: the source's bitrate is its average, and
/// the busiest 3 seconds ran at up to 1.5 times it in nine of ten recordings.
const TRIM_HEADROOM: f64 = 1.5;

/// The most video bitrate the source justifies, for a size target: above it
/// the file grows and the picture doesn't gain, so a clip that already fits
/// isn't blown up to fill the limit. An older codec than the source's needs
/// more for the same picture; a newer one gets no less. `None` when the
/// source's bitrate is unknown, or its codec isn't one measured.
///
/// Never under the bitrate that looks sharp at the plan's picture. A nearly
/// still source (slides, a screen recording) averages next to nothing with
/// its bits in a few keyframes, and results have a keyframe every 2 seconds:
/// a multiple of that average blurred them. So a capped result keeps a sharp
/// verdict too.
fn source_cap(encoder: Encoder, info: &MediaInfo, plan: &Plan) -> Option<u32> {
    let kbps = info.video_kbps.filter(|k| *k > 0.0)?;
    let source = match info.video_codec.as_deref()? {
        "h264" => Codec::H264,
        "hevc" => Codec::Hevc,
        "av1" => Codec::Av1,
        _ => return None,
    };
    let change = (efficiency(source) / efficiency(encoder.codec)).max(1.0);
    let trim = if plan.trimmed { TRIM_HEADROOM } else { 1.0 };
    let fps = plan.fps_cap.or(info.fps).unwrap_or(30.0);
    let sharp = DENSITY_SHARP / density(encoder.codec, 1.0, plan.width, plan.height, fps);
    Some((kbps * change * source_headroom(encoder.name) * trim).max(sharp).ceil() as u32)
}

impl Plan {
    /// This plan as `encoder` will carry it out: for a size target, a video
    /// bitrate no higher than the source justifies (`source_cap`). The one
    /// place that rule is applied: the window shows this plan and the engine
    /// starts from it. Picture, sound, verdict and notes stay. Start from the
    /// plan `plan` made, not from another encoder's: a cap is never raised.
    pub fn for_encoder(&self, encoder: Encoder, info: &MediaInfo) -> Plan {
        let mut plan = self.clone();
        let Some(target) = self.target_bytes else { return plan };
        if let Some(cap) = source_cap(encoder, info, self).filter(|cap| *cap < self.video_kbps) {
            plan.video_kbps = cap;
            plan.expected_bytes = bytes_of(cap + self.audio_kbps, self.duration).min(target);
        }
        plan
    }
}

/// The video bitrate the engine starts an encoder at, from the plan before
/// `for_encoder`. With a size target that is `first_aim` (two passes, never
/// measured against it, keep the plan), and never over the encoder's cap,
/// which is under the limit already and needs no margin of its own.
pub fn first_try(plan: &Plan, encoder: Encoder, info: &MediaInfo, two_passes: bool) -> u32 {
    if plan.target_bytes.is_none() {
        return plan.video_kbps;
    }
    let aimed = if two_passes { plan.video_kbps } else { first_aim(encoder.name, plan.video_kbps, plan.duration) };
    aimed.min(plan.for_encoder(encoder, info).video_kbps)
}

/// The smallest picture a hardware encoder steps down to when it can't get
/// under the limit: below 720p the result looks small (the verdict is capped
/// at soft), so there the CPU, which hits low targets, keeps the planned size.
const SMALLEST_STEP: u32 = 720;

/// The plan one ladder rung smaller, for a hardware encoder at its bitrate
/// floor: the same bitrate spread over fewer pixels. `None` when the next
/// rung would be under `SMALLEST_STEP` or `floor` (the smallest picture
/// automatic resolution may choose), or the size is unknown. Only the
/// picture changes; the verdict and notes stay the planned ones.
// shortcut: measured on NVENC only (h264_nvenc landed at 720p where it floored at 1080p); other hardware encoders take the step unmeasured.
pub fn smaller(plan: &Plan, floor: u32) -> Option<Plan> {
    let short = plan.width.min(plan.height);
    let side = LADDER.iter().copied().find(|r| *r < short && *r >= SMALLEST_STEP.max(floor))?;
    let (width, height) = scale_to_short_side(plan.width, plan.height, side);
    Some(Plan { width, height, scaled: true, ..plan.clone() })
}

/// A lower video bitrate after a result came out `size` bytes against a
/// `target`: the more careful of "scale by the miss" and "subtract the miss".
pub fn lower_bitrate(video_kbps: u32, size: u64, target: u64, duration: f64) -> u32 {
    let ratio = target as f64 / size as f64;
    let proportional = f64::from(video_kbps) * ratio * 0.97;
    let over_kbps = (size - target) as f64 * 8.0 / 1000.0 / duration.max(0.1);
    let subtractive = f64::from(video_kbps) - over_kbps * 1.25;
    // When the overshoot dwarfs the video bitrate the subtraction is
    // meaningless; scale instead.
    let lower = if subtractive > proportional * 0.5 { proportional.min(subtractive) } else { proportional };
    (lower.floor().max(16.0)) as u32
}

/// `9.7` → "9.7", `10.0` → "10".
pub fn trim_number(value: f64) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(w: u32, h: u32, duration: f64) -> MediaInfo {
        MediaInfo {
            duration,
            has_video: true,
            has_audio: true,
            width: w,
            height: h,
            display_width: w,
            display_height: h,
            fps: Some(30.0),
            ..MediaInfo::default()
        }
    }

    #[test]
    fn only_the_encoders_that_overshoot_aim_under() {
        for seconds in [5.0, 60.0] {
            assert_eq!(first_aim("hevc_nvenc", 1000, seconds), 930);
            assert_eq!(first_aim("av1_nvenc", 1000, seconds), 930);
            assert_eq!(first_aim("libx264", 1000, seconds), 960);
            assert_eq!(first_aim("libx265", 1000, seconds), 970);
            for encoder in ["libsvtav1", "hevc_qsv", "av1_amf"] {
                assert_eq!(first_aim(encoder, 1000, seconds), 1000, "{encoder}");
            }
        }
        assert_eq!(first_aim("av1_nvenc", 1, 60.0), 1);
    }

    #[test]
    fn nvenc_h264_aims_further_under_the_shorter_the_clip() {
        for (seconds, kbps) in
            [(0.1, 800), (3.0, 800), (5.0, 880), (10.0, 940), (20.0, 970), (29.0, 979), (30.0, 1000), (600.0, 1000)]
        {
            assert_eq!(first_aim("h264_nvenc", 1000, seconds), kbps, "{seconds} s");
        }
    }

    #[test]
    fn a_floored_plan_steps_one_rung_down_but_not_under_720p() {
        let options = EncodeOptions { target_mb: 20.0, auto_resolution: false, ..Default::default() };
        let big = plan(&source(2560, 1600, 140.0), None, &options).unwrap();
        let step = smaller(&big, 240).unwrap();
        assert_eq!((step.width, step.height), (2304, 1440));
        assert!(step.scaled);
        assert_eq!(
            (step.video_kbps, step.audio_kbps, step.target_bytes),
            (big.video_kbps, big.audio_kbps, big.target_bytes)
        );
        let next = smaller(&step, 240).unwrap();
        assert_eq!((next.width, next.height), (1728, 1080));
        let last = smaller(&next, 240).unwrap();
        assert_eq!((last.width, last.height), (1152, 720));
        assert!(smaller(&last, 240).is_none());
        // Portrait steps by its short side too, and an unknown size can't step.
        let tall = plan(&source(1080, 1920, 60.0), None, &options).unwrap();
        assert_eq!(smaller(&tall, 240).map(|p| (p.width, p.height)), Some((720, 1280)));
        let unknown = plan(&source(0, 0, 60.0), None, &options).unwrap();
        assert!(smaller(&unknown, 240).is_none());
        // Never under the smallest picture automatic resolution may choose.
        assert!(smaller(&tall, 1080).is_none());
        assert_eq!(smaller(&big, 1080).map(|p| p.height), Some(1440));
    }

    #[test]
    fn bitrate_math_matches_the_original() {
        // 9.7 MB over 60 s with 128 kbps audio.
        let (total, video) = bitrates(9.7, 60.0, 128.0);
        assert!((total - 1324.37).abs() < 0.01);
        assert!((video - 1196.37).abs() < 0.01);
    }

    #[test]
    fn trim_shortens_the_budget_window() {
        let info = source(1920, 1080, 120.0);
        let options = EncodeOptions { target_mb: 10.0, ..Default::default() };
        let whole = plan(&info, None, &options).unwrap();
        let cut = plan(&info, Some(Trim { start: 30.0, end: 60.0 }), &options).unwrap();
        assert!(!whole.trimmed && cut.trimmed);
        assert_eq!(cut.start, 30.0);
        assert_eq!(cut.duration, 30.0);
        // A quarter of the length gets roughly four times the bitrate.
        assert!(cut.video_kbps > whole.video_kbps * 3);
    }

    #[test]
    fn trim_validation() {
        assert!(trim_window(60.0, Some(Trim { start: 10.0, end: 5.0 })).is_err());
        assert!(trim_window(60.0, Some(Trim { start: 70.0, end: 80.0 })).is_err());
        assert!(trim_window(60.0, Some(Trim { start: -1.0, end: 5.0 })).is_err());
        // The end is clamped to the source.
        assert_eq!(trim_window(60.0, Some(Trim { start: 50.0, end: 90.0 })).unwrap(), (50.0, 10.0, true));
        // Keeping everything is not a trim.
        assert!(!trim_window(60.0, Some(Trim { start: 0.0, end: 60.0 })).unwrap().2);
    }

    #[test]
    fn auto_resolution_keeps_well_fed_sources() {
        assert_eq!(auto_short_side(1920, 1080, 4000.0, Codec::H264, 30.0, 240), None);
        assert_eq!(auto_short_side(1280, 720, 600.0, Codec::H264, 30.0, 240), None);
    }

    #[test]
    fn auto_resolution_steps_down_when_starved() {
        // 1080p at 900 kbps is 434 kbps/MP: tight, so drop to 720p.
        assert_eq!(auto_short_side(1920, 1080, 900.0, Codec::H264, 30.0, 240), Some(720));
        // 4K at 2 Mbps holds 1080p.
        assert_eq!(auto_short_side(3840, 2160, 2000.0, Codec::H264, 30.0, 240), Some(1080));
        // 1080p at 150 kbps is hopeless at 720p. 360p would be well fed but
        // looks small; 480p is a little soft, the best on offer.
        assert_eq!(auto_short_side(1920, 1080, 150.0, Codec::H264, 30.0, 240), Some(480));
        // The floor is respected.
        assert_eq!(auto_short_side(1920, 1080, 30.0, Codec::H264, 30.0, 480), Some(480));
        // Never upscale a small source.
        assert_eq!(auto_short_side(320, 240, 20.0, Codec::H264, 30.0, 240), None);
    }

    /// Trimming shorter gives every second more bits, so the verdict may
    /// only stay or improve. It once went from "720p, good" to "1080p, a
    /// little soft" when a 4K 60 fps clip was trimmed from 48 s to 40 s.
    /// Sharp may give way to good when the picture grows; that is a larger
    /// picture, not a worse one.
    #[test]
    fn shorter_trims_never_look_worse() {
        let sources = [
            (3840, 2160, 60.0, Codec::H264),
            (1920, 1080, 30.0, Codec::H264),
            (1080, 1920, 30.0, Codec::H264),
            (2560, 1440, 60.0, Codec::Hevc),
            (1280, 720, 30.0, Codec::Av1),
        ];
        for (w, h, fps, codec) in sources {
            for target_mb in [10.0, 20.0, 50.0] {
                let info = MediaInfo { fps: Some(fps), ..source(w, h, 900.0) };
                // No sound: its bitrate rises in steps, which can take a few
                // kbps from the picture as the trim shortens. The claim is
                // about the picture getting more bits.
                let options = EncodeOptions { target_mb, codec, audio: AudioChoice::None, ..Default::default() };
                let mut previous: Option<(f64, Quality)> = None;
                for tenths in (20..=6000).rev().step_by(7) {
                    let end = f64::from(tenths) / 10.0;
                    let Ok(p) = plan(&info, Some(Trim { start: 0.0, end }), &options) else { continue };
                    if let Some((longer, before)) = previous {
                        assert!(
                            p.quality.max(Quality::Good) <= before.max(Quality::Good),
                            "{w}x{h}@{fps} {codec:?} {target_mb} MB: {longer} s was {before:?}, {end} s is {:?} at {}x{}",
                            p.quality,
                            p.width,
                            p.height
                        );
                    }
                    previous = Some((end, p.quality));
                }
            }
        }
    }

    #[test]
    fn the_reported_case_keeps_its_verdict() {
        let info = MediaInfo { fps: Some(60.0), ..source(3840, 2160, 72.4) };
        let options = EncodeOptions { target_mb: 10.0, ..Default::default() };
        let longer = plan(&info, Some(Trim { start: 15.8, end: 64.3 }), &options).unwrap();
        let shorter = plan(&info, Some(Trim { start: 15.8, end: 55.4 }), &options).unwrap();
        assert!(shorter.quality <= longer.quality, "{:?} then {:?}", longer.quality, shorter.quality);
        assert!(shorter.height >= longer.height);
    }

    /// Sub20 Lite's case: a 1440p60 clip with room for 1440p, on a GPU that
    /// takes 1080p60 at most. The plan is the best within that, and its
    /// verdict is for the size that will be encoded.
    #[test]
    fn a_plan_stays_within_what_the_encoder_takes() {
        let info = MediaInfo { fps: Some(60.0), ..source(2560, 1440, 20.0) };
        let options = EncodeOptions { target_mb: 50.0, ..Default::default() };
        let free = plan(&info, None, &options).unwrap();
        assert_eq!((free.width, free.height), (2560, 1440));
        let held = plan_within(&info, None, &options, Some(1080)).unwrap();
        assert_eq!((held.width, held.height), (1920, 1080));
        assert!(held.scaled);
        assert_eq!(held.quality, rate(Codec::H264, f64::from(held.video_kbps), 1920, 1080, 60.0, true));
        assert!(held.notes.iter().any(|n| n.contains("1080p: the encoder")), "{:?}", held.notes);
        // A limit above the source changes nothing.
        assert_eq!(plan_within(&info, None, &options, Some(2160)).unwrap(), free);
        // A tight budget still steps down further, for the bitrate's sake.
        let tight = EncodeOptions { target_mb: 1.0, ..Default::default() };
        let small = plan_within(&info, None, &tight, Some(1080)).unwrap();
        assert!(small.height < 1080, "{small:?}");
        assert_eq!(small, plan(&info, None, &tight).unwrap());
        // Manual sizes are held to it too.
        let manual = EncodeOptions { auto_resolution: false, ..Default::default() };
        let p = plan_within(&info, None, &manual, Some(720)).unwrap();
        assert_eq!((p.width, p.height), (1280, 720));
        // An encoder that takes less than the floor allows gets its largest size.
        let floor = EncodeOptions { target_mb: 50.0, min_auto_height: 720, ..Default::default() };
        assert_eq!(plan_within(&info, None, &floor, Some(480)).unwrap().height, 480);
    }

    #[test]
    fn auto_resolution_treats_portrait_like_landscape() {
        assert_eq!(auto_short_side(1080, 1920, 900.0, Codec::H264, 30.0, 240), Some(720));
        let info = source(1080, 1920, 60.0);
        let options = EncodeOptions { target_mb: 8.0, ..Default::default() };
        let p = plan(&info, None, &options).unwrap();
        assert_eq!((p.width, p.height), (720, 1280));
        assert!(p.scaled);
    }

    #[test]
    fn manual_limits_and_even_dimensions() {
        let info = source(1920, 1080, 10.0);
        let options = EncodeOptions { auto_resolution: false, max_height: Some(480), ..Default::default() };
        let p = plan(&info, None, &options).unwrap();
        assert_eq!((p.width, p.height), (852, 480));

        // "720p" means the short side, whichever way the video is turned.
        let options = EncodeOptions { auto_resolution: false, max_short_side: Some(720), ..Default::default() };
        let p = plan(&source(1080, 1920, 10.0), None, &options).unwrap();
        assert_eq!((p.width, p.height), (720, 1280));
        let p = plan(&source(1920, 1080, 10.0), None, &options).unwrap();
        assert_eq!((p.width, p.height), (1280, 720));
        let p = plan(&source(640, 360, 10.0), None, &options).unwrap();
        assert_eq!((p.width, p.height), (640, 360));

        let odd = source(853, 479, 10.0);
        let options = EncodeOptions { auto_resolution: false, ..Default::default() };
        let p = plan(&odd, None, &options).unwrap();
        assert_eq!((p.width, p.height), (852, 478));
        assert!(p.scaled);
    }

    #[test]
    fn audio_yields_when_the_budget_is_tight() {
        // 4 MB over 5 minutes is 109 kbps in total.
        let info = source(1280, 720, 300.0);
        let options =
            EncodeOptions { target_mb: 4.0, container: Container::Mkv, audio: AudioChoice::Opus, ..Default::default() };
        let p = plan(&info, None, &options).unwrap();
        assert_eq!(p.audio, Some(AudioCodec::Opus));
        assert_eq!(p.audio_kbps, 32);
        assert!(p.video_kbps >= 70);
    }

    #[test]
    fn impossible_targets_are_refused_with_advice() {
        let info = source(1920, 1080, 3600.0);
        let options = EncodeOptions { target_mb: 4.0, ..Default::default() };
        let err = plan(&info, None, &options).unwrap_err().to_string();
        assert!(err.contains("too small"), "{err}");
    }

    #[test]
    fn a_long_video_too_big_for_the_size_says_how_much_fits() {
        // Two hours of 4K at 60 fps, the sort of thing a stream recording is.
        let info = MediaInfo { fps: Some(60.0), ..source(3840, 2160, 7200.0) };
        let free = EncodeOptions { target_mb: 20.0, ..Default::default() };
        let err = plan(&info, None, &free).unwrap_err().to_string();
        assert_eq!(
            err,
            "20 MB is too small for 2 hours of video: it holds 37 minutes at most. Trim it shorter or raise the size."
        );
        // And what it says fits does fit.
        let trim = Some(Trim { start: 0.0, end: 37.0 * 60.0 });
        assert!(plan(&info, trim, &free).is_ok());

        // The large sizes plan it, at a smaller picture.
        let boosted = plan(&info, None, &EncodeOptions { target_mb: 500.0, ..Default::default() }).unwrap();
        assert_eq!((boosted.width, boosted.height), (1280, 720));
        let nitro = plan(&info, None, &EncodeOptions { target_mb: 1024.0, ..Default::default() }).unwrap();
        assert_eq!(nitro.quality, Quality::Good);
    }

    #[test]
    fn mp4_swaps_opus_for_aac_and_silent_sources_get_no_audio() {
        let info = source(1280, 720, 30.0);
        let p = plan(&info, None, &EncodeOptions::default()).unwrap();
        assert_eq!(p.audio, Some(AudioCodec::Aac));

        let silent = MediaInfo { has_audio: false, ..source(1280, 720, 30.0) };
        let p = plan(&silent, None, &EncodeOptions::default()).unwrap();
        assert_eq!((p.audio, p.audio_kbps), (None, 0));
    }

    #[test]
    fn sound_that_cant_be_read_is_left_out_and_said() {
        let options = EncodeOptions::default();
        let phone = MediaInfo { audio_tracks: 1, unreadable_audio: vec![1], ..source(1920, 1080, 30.0) };
        let p = plan(&phone, None, &options).unwrap();
        assert_eq!(p.audio, Some(AudioCodec::Aac));
        assert_eq!(p.notes, ["Left out: 1 of the 2 sound tracks, which Sub20 can't read."]);

        // The count is of what is mixed.
        let three = MediaInfo { audio_tracks: 2, ..phone.clone() };
        let p = plan(&three, None, &options).unwrap();
        assert!(p.notes.iter().any(|n| n == "The 2 sound tracks are mixed into one."), "{:?}", p.notes);

        let none = MediaInfo { has_audio: false, audio_tracks: 0, ..phone };
        let p = plan(&none, None, &options).unwrap();
        assert_eq!((p.audio, p.audio_kbps), (None, 0));
        assert_eq!(p.notes, ["Sub20 can't read this video's sound, so the result has none."]);
        let sound_only = EncodeOptions { audio_only: true, ..options.clone() };
        assert!(plan(&none, None, &sound_only).unwrap_err().to_string().contains("can't read this video's sound"));
        let muted = EncodeOptions { audio: AudioChoice::None, ..options };
        assert!(plan(&none, None, &muted).unwrap().notes.is_empty(), "nobody asked for the sound");
    }

    #[test]
    fn the_log_says_what_happens_to_several_sound_tracks() {
        let recording = MediaInfo { audio_tracks: 2, ..source(1920, 1080, 30.0) };
        let p = plan(&recording, None, &EncodeOptions::default()).unwrap();
        assert!(p.notes.iter().any(|n| n == "The 2 sound tracks are mixed into one."), "{:?}", p.notes);

        let first = EncodeOptions { mix_audio: false, ..Default::default() };
        let p = plan(&recording, None, &first).unwrap();
        assert!(p.notes.iter().any(|n| n == "Only the first of 2 sound tracks is kept."), "{:?}", p.notes);

        let muted = EncodeOptions { audio: AudioChoice::None, ..Default::default() };
        let p = plan(&recording, None, &muted).unwrap();
        assert!(!p.notes.iter().any(|n| n.contains("sound tracks")), "{:?}", p.notes);
    }

    #[test]
    fn frame_rate_cap_only_applies_to_faster_sources() {
        let mut info = source(1280, 720, 30.0);
        info.fps = Some(60.0);
        let options = EncodeOptions { max_fps: Some(30.0), ..Default::default() };
        assert_eq!(plan(&info, None, &options).unwrap().fps_cap, Some(30.0));
        info.fps = Some(24.0);
        assert_eq!(plan(&info, None, &options).unwrap().fps_cap, None);
    }

    #[test]
    fn the_source_caps_the_bitrate() {
        let cap = |encoder: &str, codec: &str, kbps: Option<f64>, trimmed: bool| {
            let info = MediaInfo { video_codec: Some(codec.into()), video_kbps: kbps, ..source(1920, 1080, 20.0) };
            let trim = trimmed.then_some(Trim { start: 2.0, end: 12.0 });
            let options = EncodeOptions { target_mb: 100.0, ..Default::default() };
            source_cap(crate::encoders::find(encoder).unwrap(), &info, &plan(&info, trim, &options).unwrap())
        };
        // The same codec: the encoder's headroom alone.
        assert_eq!(cap("h264_nvenc", "h264", Some(4000.0), false), Some(6000));
        assert_eq!(cap("libx264", "h264", Some(4000.0), false), Some(10_000));
        // A trimmed clip may be the busy part.
        assert_eq!(cap("h264_nvenc", "h264", Some(4000.0), true), Some(9000));
        // An older codec needs more for the same picture; a newer one gets no less.
        assert_eq!(cap("h264_nvenc", "hevc", Some(4000.0), false), Some(9000));
        assert_eq!(cap("h264_nvenc", "av1", Some(4000.0), false), Some(10_800));
        assert_eq!(cap("av1_nvenc", "h264", Some(4000.0), false), Some(6000));
        // A nearly still source keeps what looks sharp, never a multiple of almost nothing.
        let still = cap("h264_nvenc", "h264", Some(100.0), false).unwrap();
        assert_eq!(still, 2904);
        assert_eq!(rate(Codec::H264, f64::from(still), 1920, 1080, 30.0, false), Quality::Sharp);
        assert_eq!(cap("hevc_nvenc", "h264", Some(100.0), false), Some(1936));
        // Nothing to go by: no cap.
        assert_eq!(cap("h264_nvenc", "h264", None, false), None);
        assert_eq!(cap("h264_nvenc", "prores", Some(4000.0), false), None);
    }

    /// The number the window shows (`for_encoder`) is the one the engine starts
    /// from, but for the margin under it that some encoders get.
    #[test]
    fn the_bitrate_shown_is_the_bitrate_used() {
        let info = |kbps: f64| MediaInfo {
            video_codec: Some("h264".into()),
            video_kbps: Some(kbps),
            ..source(1920, 1080, 20.0)
        };
        let trim = Some(Trim { start: 2.0, end: 12.0 });
        let sized = EncodeOptions { target_mb: 20.0, ..Default::default() };
        let typed = EncodeOptions { video_kbps: Some(9000.0), ..Default::default() };
        // 20 MB is about 8000 kbps for 20 s and 16,000 for 10 s.
        for (what, info, trim, options, nvenc, cpu) in [
            ("capped", info(3000.0), None, &sized, Some(4500), Some(7500)),
            ("capped on NVENC only", info(4000.0), None, &sized, Some(6000), None),
            ("uncapped", info(20_000.0), None, &sized, None, None),
            ("trimmed", info(3000.0), trim, &sized, Some(6750), Some(11_250)),
            // Its margin follows the 10 s kept, not the 20 s of the source.
            ("trimmed, uncapped", info(20_000.0), trim, &sized, None, None),
            ("typed", info(3000.0), None, &typed, None, None),
        ] {
            let planned = plan(&info, trim, options).unwrap();
            for (name, cap) in [("h264_nvenc", nvenc), ("libx264", cpu)] {
                let encoder = crate::encoders::find(name).unwrap();
                let shown = planned.for_encoder(encoder, &info);
                assert_eq!(shown.video_kbps, cap.unwrap_or(planned.video_kbps), "{what}, {name}");
                // Two passes get no margin, so they start at the number shown.
                assert_eq!(first_try(&planned, encoder, &info, true), shown.video_kbps, "{what}, {name}");
                let margin = if cap.is_some() || planned.target_bytes.is_none() {
                    0.0
                } else {
                    first_aim_margin(name, planned.duration)
                };
                let start = (f64::from(shown.video_kbps) * (1.0 - margin)).round() as u32;
                assert_eq!(first_try(&planned, encoder, &info, false), start, "{what}, {name}");
                // Asked again, the plan is the same, and only two of its figures ever change.
                assert_eq!(shown.for_encoder(encoder, &info), shown, "{what}, {name}");
                let same =
                    Plan { video_kbps: planned.video_kbps, expected_bytes: planned.expected_bytes, ..shown.clone() };
                assert_eq!(same, planned, "{what}, {name}");
                assert_eq!(shown.expected_bytes < planned.expected_bytes, cap.is_some(), "{what}, {name}");
            }
        }
    }

    /// A cap never goes under the sharp rate, so the planned verdict is still
    /// the capped bitrate's own.
    #[test]
    fn a_capped_plan_keeps_its_verdict() {
        let mut capped = 0;
        for (width, height, fps) in [(1920, 1080, 30.0), (2560, 1440, 60.0), (3840, 2160, 60.0), (640, 360, 24.0)] {
            for kbps in [50.0, 1000.0, 6000.0, 30_000.0] {
                for (codec, name) in [(Codec::H264, "h264_nvenc"), (Codec::Hevc, "libx265"), (Codec::Av1, "av1_nvenc")]
                {
                    for side in [None, Some(720), Some(360)] {
                        let info = MediaInfo {
                            fps: Some(fps),
                            video_codec: Some("hevc".into()),
                            video_kbps: Some(kbps),
                            ..source(width, height, 20.0)
                        };
                        let options = EncodeOptions {
                            target_mb: 200.0,
                            codec,
                            auto_resolution: side.is_none(),
                            max_short_side: side,
                            ..Default::default()
                        };
                        let planned = plan(&info, None, &options).unwrap();
                        let shown = planned.for_encoder(crate::encoders::find(name).unwrap(), &info);
                        capped += u32::from(shown.video_kbps < planned.video_kbps);
                        let own =
                            rate(codec, f64::from(shown.video_kbps), shown.width, shown.height, fps, shown.scaled);
                        assert_eq!(own, shown.quality, "{width}x{height} {kbps} kbps on {name}: {shown:?}");
                    }
                }
            }
        }
        assert!(capped > 50, "only {capped} capped cases");
    }

    #[test]
    fn fixed_bitrate_mode_ignores_the_size() {
        let info = source(1280, 720, 30.0);
        let options = EncodeOptions { video_kbps: Some(2500.0), ..Default::default() };
        let p = plan(&info, None, &options).unwrap();
        assert_eq!(p.video_kbps, 2500);
        assert_eq!(p.target_bytes, None);
    }

    #[test]
    fn constant_quality_is_bounded_and_fixed_bitrate_ignores_it() {
        let info = source(1280, 720, 30.0);
        for quality in [MIN_CQ - 1, MAX_CQ + 1] {
            let invalid = EncodeOptions { cq: Some(quality), ..Default::default() };
            let error = plan(&info, None, &invalid).unwrap_err().to_string();
            assert!(error.contains("between 1 and 51"), "{error}");
            let fixed = EncodeOptions { video_kbps: Some(2500.0), cq: Some(quality), ..Default::default() };
            assert!(plan(&info, None, &fixed).is_ok());
        }
        for quality in [MIN_CQ, MAX_CQ] {
            let valid = EncodeOptions { cq: Some(quality), ..Default::default() };
            assert!(plan(&info, None, &valid).is_ok());
        }
    }
}
