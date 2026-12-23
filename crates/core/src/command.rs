//! Building FFmpeg argument lists.

use std::ffi::OsString;
use std::path::Path;

use crate::encoders::{Codec, Encoder, Family};
use crate::job::{Container, Effort, EncodeOptions};
use crate::plan::Plan;
use crate::probe::MediaInfo;

/// Which pass of the encode this command is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pass {
    Single,
    /// Analysis pass: writes statistics, no output file.
    First,
    Second,
}

/// Everything needed to write one command line.
#[derive(Clone, Debug)]
pub struct EncodeArgs<'a> {
    pub input: &'a Path,
    pub output: &'a Path,
    pub info: &'a MediaInfo,
    pub plan: &'a Plan,
    pub options: &'a EncodeOptions,
    pub encoder: Encoder,
    /// VAAPI render node for QSV/VAAPI on Linux, e.g. `/dev/dri/renderD128`.
    pub device: Option<&'a str>,
    /// Video bitrate for this attempt. Starts at the plan's and drops when a
    /// result comes out too big.
    pub video_kbps: u32,
    /// Constant-quality value for this attempt. `None` uses bitrate rate
    /// control; the engine sets this only for the first CQ attempt.
    pub cq: Option<u32>,
    pub hardware_decode: bool,
    /// Where to start decoding a source whose own seek would lose picture
    /// (`probe::lead`).
    pub lead: Option<Lead>,
    pub pass: Pass,
    /// Turn an HDR source into ordinary colour (SDR). Set when the source is
    /// HDR and this FFmpeg can (`Report::tone_map`).
    pub tone_map: bool,
}

/// HDR to SDR: to linear light, BT.2020 to BT.709 primaries, Mobius
/// tone mapping, back to BT.709 video levels in 8 bits. Without this an HDR
/// clip plays grey and washed out: on a generated PQ clip, saturation came
/// out at 23 against the original's 114. Mobius kept the most of it (87;
/// Hable 64, Reinhard 81) and the most contrast.
pub const TONE_MAP: &str =
    "zscale=t=linear:npl=100,format=gbrpf32le,zscale=p=bt709,tonemap=tonemap=mobius:desat=0,zscale=t=bt709:m=bt709:r=tv,format=yuv420p";

struct Args(Vec<OsString>);

impl Args {
    fn push(&mut self, value: impl Into<OsString>) -> &mut Self {
        self.0.push(value.into());
        self
    }
    fn extend<I, S>(&mut self, values: I) -> &mut Self
    where
        I: IntoIterator<Item = S>,
        S: Into<OsString>,
    {
        self.0.extend(values.into_iter().map(Into::into));
        self
    }
}

/// True when the normal bitrate path runs a second pass at [`Effort::Max`].
/// The engine bypasses this for its optional single-pass CQ first attempt.
pub fn uses_two_passes(encoder: Encoder, options: &EncodeOptions) -> bool {
    options.effort == Effort::Max && options.video_kbps.is_none() && matches!(encoder.name, "libx264" | "libx265")
}

/// Device setup that must come before the input.
fn device_flags(encoder: Encoder, device: Option<&str>) -> Vec<String> {
    let s = |v: &str| v.to_string();
    match encoder.family {
        Family::Qsv if cfg!(windows) => {
            vec![s("-init_hw_device"), s("qsv=hw"), s("-filter_hw_device"), s("hw")]
        }
        Family::Qsv => {
            let device = device.unwrap_or("/dev/dri/renderD128");
            vec![
                s("-init_hw_device"),
                format!("vaapi=va:{device}"),
                s("-init_hw_device"),
                s("qsv=hw@va"),
                s("-filter_hw_device"),
                s("hw"),
            ]
        }
        Family::Vaapi => {
            let device = device.unwrap_or("/dev/dri/renderD128");
            vec![s("-init_hw_device"), format!("vaapi=va:{device}"), s("-filter_hw_device"), s("va")]
        }
        _ => Vec::new(),
    }
}

/// The frame format handed to QSV/VAAPI. HEVC keeps 10-bit sources 10-bit,
/// unless tone mapping has already made them 8-bit.
fn surface_format(args: &EncodeArgs) -> &'static str {
    let ten_bit_capable = matches!(args.encoder.name, "hevc_qsv" | "hevc_vaapi");
    if ten_bit_capable && args.info.is_high_bit_depth() && !args.tone_map {
        "p010le"
    } else {
        "nv12"
    }
}

/// The `-vf` chain: tone mapping, scale, frame-rate cap, then upload to
/// the GPU if needed.
fn video_filters(args: &EncodeArgs) -> Vec<String> {
    let plan = args.plan;
    let mut filters = Vec::new();
    if args.tone_map {
        filters.push(TONE_MAP.to_string());
    }
    if plan.scaled && plan.width > 0 && plan.height > 0 {
        filters.push(format!("scale={}:{}:flags=bicubic", plan.width, plan.height));
    }
    if let Some(cap) = plan.fps_cap {
        filters.push(format!("fps=fps={cap}"));
    }
    let format = surface_format(args);
    match args.encoder.family {
        Family::Qsv if cfg!(windows) => filters.push(format!("format={format}")),
        Family::Qsv => filters.push(format!("format={format},hwupload=extra_hw_frames=64")),
        Family::Vaapi => filters.push(format!("format={format}|vaapi,hwupload")),
        _ => {}
    }
    filters
}

/// Pixel format and profile flags.
fn format_flags(args: &EncodeArgs) -> Vec<&'static str> {
    let encoder = args.encoder;
    match encoder.family {
        Family::Qsv | Family::Vaapi => {
            if surface_format(args) == "p010le" {
                vec!["-profile:v", "main10"]
            } else {
                Vec::new()
            }
        }
        Family::Mf => vec!["-pix_fmt", "yuv420p", "-hw_encoding", "1"],
        Family::Nvenc | Family::Amf => match encoder.codec {
            Codec::H264 => vec!["-pix_fmt", "yuv420p", "-profile:v", "high"],
            Codec::Hevc => vec!["-pix_fmt", "yuv420p", "-profile:v", "main"],
            Codec::Av1 => vec!["-pix_fmt", "yuv420p"],
        },
        Family::Cpu if encoder.name == "libx264" => vec!["-pix_fmt", "yuv420p", "-profile:v", "high"],
        Family::Cpu => vec!["-pix_fmt", "yuv420p"],
    }
}

/// Speed/quality flags. Each family has its own vocabulary.
fn effort_flags(encoder: Encoder, options: &EncodeOptions) -> Vec<String> {
    let i = options.effort.index();
    let pair = |flag: &str, value: &str| vec![flag.to_string(), value.to_string()];
    match (encoder.family, encoder.name) {
        (Family::Nvenc, _) => {
            let preset = ["p1", "p2", "p3", "p4", "p5", "p6", "p7", "p7"][i];
            let mut flags = pair("-preset", preset);
            flags.extend(pair("-tune", options.tune.id()));
            flags
        }
        (Family::Qsv, _) => {
            let preset = ["veryfast", "faster", "fast", "medium", "slow", "slower", "veryslow", "veryslow"][i];
            pair("-preset", preset)
        }
        // These take driver-specific controls; FFmpeg's generic preset does
        // not travel well, so rate control alone steers them.
        (Family::Vaapi | Family::Amf | Family::Mf, _) => Vec::new(),
        (_, "libx264") => {
            let preset = ["ultrafast", "superfast", "veryfast", "faster", "fast", "medium", "slow", "veryslow"][i];
            let mut flags = pair("-preset", preset);
            flags.extend(pair("-tune", "film"));
            flags
        }
        (_, "libx265") => {
            let preset = ["ultrafast", "superfast", "veryfast", "faster", "fast", "medium", "slow", "slower"][i];
            pair("-preset", preset)
        }
        (_, "libsvtav1") => {
            // SVT-AV1 presets run from 13 (fastest) to 0 (slowest).
            let preset = ["12", "10", "9", "8", "7", "6", "4", "3"][i];
            pair("-preset", preset)
        }
        (_, "libaom-av1") => {
            let speed = ["8", "7", "6", "5", "4", "4", "2", "1"][i];
            let mut flags = pair("-cpu-used", speed);
            flags.extend(pair("-row-mt", "1"));
            flags
        }
        _ => Vec::new(),
    }
}

/// Whether this encoder has a confirmed constant-quality mapping. Encoders
/// without one stay on the normal bitrate path rather than guessing flags.
pub fn supports_cq(encoder: Encoder) -> bool {
    matches!(
        encoder.name,
        "libx264"
            | "libx265"
            | "libsvtav1"
            | "libaom-av1"
            | "h264_nvenc"
            | "hevc_nvenc"
            | "av1_nvenc"
            | "h264_vaapi"
            | "hevc_vaapi"
    )
}

/// Constant-quality flags for an encoder, or `None` when it has no confirmed
/// mapping. The shared 1–51 scale avoids encoder-specific zero values, which
/// can mean lossless, unset, or automatic.
fn cq_flags(encoder: Encoder, quality: u32) -> Option<Vec<String>> {
    let s = |value: &str| value.to_string();
    let flags = match encoder.name {
        "libx264" | "libx265" => vec![s("-crf"), quality.to_string()],
        "libsvtav1" | "libaom-av1" => vec![s("-crf"), quality.to_string(), s("-b:v"), s("0")],
        "h264_nvenc" | "hevc_nvenc" | "av1_nvenc" => {
            vec![s("-rc"), s("vbr"), s("-cq"), quality.to_string(), s("-b:v"), s("0")]
        }
        "h264_vaapi" | "hevc_vaapi" => vec![s("-rc_mode"), s("CQP"), s("-qp"), quality.to_string()],
        _ => return None,
    };
    Some(flags)
}

/// Average bitrate with a 1.2× peak and a two-second buffer. SVT-AV1 does not
/// accept a peak without CRF, so it gets the average alone, held to it from
/// below by [`SVT_AV1_UNDERSHOOT`]. When `cq` is set and supported, these
/// bitrate flags are replaced by the encoder's constant-quality flags.
fn rate_flags(encoder: Encoder, kbps: u32, cq: Option<u32>) -> Vec<String> {
    if let Some(quality) = cq {
        if let Some(flags) = cq_flags(encoder, quality) {
            return flags;
        }
    }
    let mut flags = vec!["-b:v".to_string(), format!("{kbps}k")];
    if encoder.name == "libsvtav1" {
        flags.extend(["-svtav1-params".to_string(), format!("undershoot-pct={SVT_AV1_UNDERSHOOT}")]);
    } else {
        flags.extend([
            "-maxrate".to_string(),
            format!("{}k", (f64::from(kbps) * 1.2) as u32),
            "-bufsize".to_string(),
            format!("{}k", kbps * 2),
        ]);
    }
    flags
}

/// How far under the bitrate SVT-AV1's rate control may land, in percent.
/// Left at its default, it came out at 60 to 69% of the target on some
/// clips (the 2560×1600 recordings, a noisy 1080p60 clip), giving quality
/// away; at 5 those land at 90 to 93% and no case of 26 went over, the
/// largest still 98.8% (`record.md`, "SVT-AV1 held to its bitrate"). The
/// aim trainer recording still lands at 60%: it needs less than the plan
/// even at CRF 10.
// shortcut: measured on SVT-AV1 v4.2.0 at Sub20's default effort (preset 8) on one machine; other presets and older SVT-AV1 builds (a distribution's FFmpeg) are unmeasured, and the strict loop still catches a miss.
const SVT_AV1_UNDERSHOOT: u32 = 5;

/// Goes before every source's `-i`, and to FFprobe. FFmpeg reads an input
/// as a URL, so a "path" such as `http://…` or `concat:a|b` would reach the
/// network or other files; a source is always a local file.
pub const LOCAL_ONLY: [&str; 2] = ["-protocol_whitelist", "file"];

/// On every output, encoded or cut: none of the source's tags (the file's or
/// a track's) and none of its chapters. FFmpeg copies them by default, and a
/// clip can say where it was filmed, in a result made to be posted. Playback
/// needs none of them: the filters turn the picture, and its colour isn't
/// kept in tags.
pub const NO_METADATA: [&str; 4] = ["-map_metadata", "-1", "-map_chapters", "-1"];

/// Seconds between keyframes in a result. A result is cut by copying its
/// packets (`cut`), and a copy can only start on a keyframe; the encoders'
/// own default (250 frames, over 8 seconds at 30 fps) made that cut too
/// coarse. Players also seek to keyframes, Discord's among them.
pub const KEYFRAME_SECONDS: f64 = 2.0;

/// Frames between keyframes: [`KEYFRAME_SECONDS`] at the output frame rate
/// (60 when the source doesn't say).
fn keyframe_interval(args: &EncodeArgs) -> u32 {
    let source = args.info.fps.filter(|fps| *fps > 0.0).unwrap_or(60.0);
    let fps = args.plan.fps_cap.map_or(source, |cap| cap.min(source));
    (fps * KEYFRAME_SECONDS).round().max(1.0) as u32
}

/// Where the sound comes from: every audio track mixed into one, or the first.
/// Those FFmpeg can't decode don't count: mapping one stops the whole job.
///
/// Each track is made stereo first (a mono microphone lands in the middle),
/// then they are summed at full volume: `amix` would otherwise divide each by
/// the number of tracks, and the game would come out quieter than it was.
/// The limiter catches the peaks the sum pushes over full scale.
///
/// `amix` joins what each track holds and takes no notice of when it plays, so
/// `aresample` first fills a late start and any hole with silence. It leaves a
/// sound within 0.1 s of its time alone.
/// shortcut: it makes a late start's silence in one piece (1.6 GB for a track an
/// hour late), delay the track another way if a real recording needs it.
fn audio_input(args: &EncodeArgs, required: bool) -> Vec<String> {
    let tracks = args.info.sound_tracks();
    if !args.options.mix_audio || tracks.len() < 2 {
        let first = tracks.first().unwrap_or(&0);
        return vec!["-map".into(), format!("0:a:{first}{}", if required { "" } else { "?" })];
    }
    let mut graph = String::new();
    for i in &tracks {
        graph.push_str(&format!("[0:a:{i}]aresample=async=1:first_pts=0,aformat=channel_layouts=stereo[a{i}];"));
    }
    for i in &tracks {
        graph.push_str(&format!("[a{i}]"));
    }
    graph.push_str(&format!(
        "amix=inputs={}:duration=longest:normalize=0,alimiter=limit=0.95:level=false[mix]",
        tracks.len()
    ));
    vec!["-filter_complex".into(), graph, "-map".into(), "[mix]".into()]
}

/// The extension the output file gets.
pub fn extension(plan: &Plan, options: &EncodeOptions) -> &'static str {
    if options.audio_only {
        match plan.audio {
            Some(crate::plan::AudioCodec::Opus) => "opus",
            _ => "m4a",
        }
    } else {
        match options.container {
            Container::Mp4 => "mp4",
            Container::Mkv => "mkv",
        }
    }
}

fn seconds(value: f64) -> String {
    format!("{value:.3}")
}

/// How to reach a moment of an MPEG stream so that its picture can be decoded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lead {
    /// Seconds before that moment that are decoded and dropped.
    pub seconds: f64,
    /// What the file's clock says at its beginning.
    pub clock: f64,
}

/// What goes before the input and after it to begin at `start`.
///
/// With a lead FFmpeg is told what the clock says at the seek, instead of
/// working it out. Its own way counts from the first track that is used, so
/// the first of two passes, which leaves out the sound, can see other frames
/// than the second; it takes a still of over ten seconds for a fault in the
/// clock and shows what follows it too early; and 6.1.1 (Ubuntu 24.04's)
/// comes out early by what the clock says at the file's beginning.
// shortcut: a clock that jumps inside the trim, as where two recordings were joined, is taken at its word: a jump ahead leaves the result short, and one back can leave the sound of both parts in it. Cut the file at the jump if such files turn up.
pub fn seek(start: f64, lead: Option<Lead>) -> [Vec<String>; 2] {
    let at = start - lead.map_or(0.0, |lead| lead.seconds);
    let mut before = Vec::new();
    if let Some(lead) = lead {
        before.extend(["-copyts", "-noaccurate_seek", "-itsoffset"].map(String::from));
        // A microsecond off, or 4.4.2 (Ubuntu 22.04's) goes back to its own way at the beginning.
        before.push(format!("{:.6}", 0.000001 - lead.clock - at));
    }
    if at > 0.0 {
        before.extend(["-ss".into(), seconds(at)]);
    }
    let after = lead.map(|lead| vec!["-ss".into(), seconds(lead.seconds)]).unwrap_or_default();
    [before, after]
}

/// Builds the arguments that follow the `ffmpeg` binary.
///
/// Two-pass encodes write their statistics to the working directory, so the
/// caller must run both passes from the same private folder.
pub fn build(args: &EncodeArgs) -> Vec<OsString> {
    let plan = args.plan;
    let mut a = Args(Vec::new());
    a.push("-y");

    if args.hardware_decode && !args.options.audio_only {
        // Frames come back to system memory, so the filters below still apply.
        a.extend(["-hwaccel", "auto"]);
    }
    if !args.options.audio_only {
        a.extend(device_flags(args.encoder, args.device));
    }
    // Seeking before the input is fast and, because we re-encode, exact.
    let [before, after] = if plan.trimmed { seek(plan.start, args.lead) } else { Default::default() };
    a.extend(before);
    a.extend(LOCAL_ONLY);
    a.push("-i").push(args.input.as_os_str());
    a.extend(after);
    if plan.trimmed {
        a.push("-t").push(seconds(plan.duration));
    }
    a.extend(NO_METADATA);

    if args.options.audio_only {
        a.extend(audio_input(args, true));
        a.extend(["-vn", "-sn", "-dn"]);
        let codec = plan.audio.map(|c| c.encoder()).unwrap_or("aac");
        a.extend(["-c:a", codec]).push("-b:a").push(format!("{}k", plan.audio_kbps));
        if codec == "aac" {
            a.extend(["-movflags", "+faststart"]);
        }
        a.extend(["-progress", "pipe:1", "-nostats"]);
        a.push(args.output.as_os_str());
        return a.0;
    }

    // One video track (cover art does not count), the sound (every track
    // mixed, or the first; see `audio_input`), nothing else.
    a.extend(["-map", "0:V:0"]);
    let filters = video_filters(args);
    if !filters.is_empty() {
        a.push("-vf").push(filters.join(","));
    }
    a.push("-c:v").push(args.encoder.name);
    a.extend(format_flags(args));
    if args.tone_map {
        // Say what the picture now is, so players don't treat it as HDR.
        a.extend(["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709"]);
    }
    a.extend(rate_flags(args.encoder, args.video_kbps, args.cq));
    a.push("-g").push(keyframe_interval(args).to_string());
    a.extend(effort_flags(args.encoder, args.options));

    match (args.pass, args.encoder.name) {
        (Pass::Single, _) => {}
        (Pass::First, "libx264") => {
            a.extend(["-pass", "1"]);
        }
        (Pass::Second, "libx264") => {
            a.extend(["-pass", "2"]);
        }
        (Pass::First, _) => {
            a.extend(["-x265-params", "pass=1"]);
        }
        (Pass::Second, _) => {
            a.extend(["-x265-params", "pass=2"]);
        }
    }

    if args.pass == Pass::First {
        a.extend(["-an", "-sn", "-dn", "-progress", "pipe:1", "-nostats", "-f", "null", "-"]);
        return a.0;
    }

    match plan.audio {
        Some(codec) => {
            a.extend(audio_input(args, false));
            a.extend(["-c:a", codec.encoder()]);
            a.push("-b:a").push(format!("{}k", plan.audio_kbps));
            // Opus tops out at 255 kbps per channel pair; surround needs a layout hint.
            if codec == crate::plan::AudioCodec::Opus && args.info.audio_channels.unwrap_or(2) > 2 {
                a.extend(["-ac", "2"]);
            }
        }
        None => {
            a.push("-an");
        }
    }
    a.extend(["-sn", "-dn"]);

    if args.options.container == Container::Mp4 {
        // Apple players only recognize HEVC in MP4 under this tag.
        if args.encoder.codec == Codec::Hevc {
            a.extend(["-tag:v", "hvc1"]);
        }
        if args.options.fast_finalize {
            a.extend(["-movflags", "+frag_keyframe+empty_moov+default_base_moof"]);
        } else {
            a.extend(["-movflags", "+faststart"]);
        }
    }

    a.extend(["-progress", "pipe:1", "-nostats"]);
    a.push(args.output.as_os_str());
    a.0
}

/// A one-line rendering for the log. Not safe to paste into a shell.
pub fn display(binary: &Path, args: &[OsString]) -> String {
    let mut text = binary.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    for arg in args {
        let arg = arg.to_string_lossy();
        text.push(' ');
        if arg.contains(' ') {
            text.push('"');
            text.push_str(&arg);
            text.push('"');
        } else {
            text.push_str(&arg);
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encoders::find;
    use crate::job::{AudioChoice, Trim};
    use crate::plan::plan;

    fn source() -> MediaInfo {
        MediaInfo {
            duration: 60.0,
            has_video: true,
            has_audio: true,
            width: 1920,
            height: 1080,
            display_width: 1920,
            display_height: 1080,
            fps: Some(60.0),
            pixel_format: Some("yuv420p".into()),
            audio_channels: Some(2),
            audio_tracks: 1,
            ..MediaInfo::default()
        }
    }

    fn render(info: &MediaInfo, trim: Option<Trim>, options: &EncodeOptions, encoder: &str, pass: Pass) -> String {
        render_from(None, info, trim, options, encoder, pass)
    }

    fn render_from(
        lead: Option<Lead>,
        info: &MediaInfo,
        trim: Option<Trim>,
        options: &EncodeOptions,
        encoder: &str,
        pass: Pass,
    ) -> String {
        let p = plan(info, trim, options).unwrap();
        let args = EncodeArgs {
            input: Path::new("/in/clip.mov"),
            output: Path::new("/out/clip.mp4"),
            info,
            plan: &p,
            options,
            encoder: find(encoder).unwrap(),
            device: Some("/dev/dri/renderD129"),
            video_kbps: p.video_kbps,
            cq: options.cq,
            hardware_decode: options.hardware_decode,
            lead,
            pass,
            tone_map: info.hdr.is_some(),
        };
        build(&args).iter().map(|s| s.to_string_lossy().into_owned()).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn x264_with_trim_scale_and_fps_cap() {
        let options = EncodeOptions { target_mb: 8.0, max_fps: Some(30.0), ..Default::default() };
        let cmd = render(&source(), Some(Trim { start: 5.0, end: 35.0 }), &options, "libx264", Pass::Single);
        assert!(
            cmd.starts_with("-y -ss 5.000 -protocol_whitelist file -i /in/clip.mov -t 30.000 -map_metadata"),
            "{cmd}"
        );
        assert!(cmd.contains("-vf fps=fps=30 "), "{cmd}");
        assert!(
            cmd.contains("-c:v libx264 -pix_fmt yuv420p -profile:v high -b:v 2057k -maxrate 2468k -bufsize 4114k"),
            "{cmd}"
        );
        assert!(cmd.contains("-preset faster -tune film"), "{cmd}");
        assert!(cmd.contains("-map 0:a:0? -c:a aac -b:a 128k"), "{cmd}");
        assert!(cmd.ends_with("-movflags +faststart -progress pipe:1 -nostats /out/clip.mp4"), "{cmd}");
    }

    #[test]
    fn no_command_copies_the_sources_tags_or_chapters() {
        let audio_only = EncodeOptions { audio_only: true, ..Default::default() };
        let mkv = EncodeOptions { container: Container::Mkv, ..Default::default() };
        for (options, pass) in [
            (EncodeOptions::default(), Pass::Single),
            (EncodeOptions::default(), Pass::First),
            (EncodeOptions::default(), Pass::Second),
            (mkv, Pass::Single),
            (audio_only, Pass::Single),
        ] {
            let cmd = render(&source(), None, &options, "libx264", pass);
            assert!(cmd.contains(" -i /in/clip.mov -map_metadata -1 -map_chapters -1 "), "{pass:?}: {cmd}");
        }
    }

    #[test]
    fn a_keyframe_comes_every_two_seconds_at_the_output_rate() {
        let at = |info: &MediaInfo, options: &EncodeOptions, encoder: &str| {
            render(info, None, options, encoder, Pass::Single)
        };
        let capped = EncodeOptions { max_fps: Some(30.0), ..Default::default() };
        assert!(at(&source(), &EncodeOptions::default(), "libx264").contains(" -g 120 "));
        assert!(at(&source(), &capped, "h264_nvenc").contains(" -g 60 "));
        let unknown = MediaInfo { fps: None, ..source() };
        assert!(at(&unknown, &EncodeOptions::default(), "libsvtav1").contains(" -g 120 "));
        let slow = MediaInfo { fps: Some(23.976), ..source() };
        assert!(at(&slow, &capped, "libx265").contains(" -g 48 "));
    }

    #[test]
    fn a_lead_is_decoded_and_dropped() {
        let trim = Some(Trim { start: 12.5, end: 14.5 });
        let from = |seconds: f64, pass| {
            let lead = Some(Lead { seconds, clock: 1.41 });
            render_from(lead, &source(), trim, &EncodeOptions::default(), "libx264", pass)
        };
        for pass in [Pass::Single, Pass::First, Pass::Second] {
            let cmd = from(4.046, pass);
            let seeks = "-copyts -noaccurate_seek -itsoffset -9.863999 -ss 8.454 \
                         -protocol_whitelist file -i /in/clip.mov -ss 4.046 -t 2.000 -map_metadata";
            assert!(cmd.contains(seeks), "{pass:?}: {cmd}");
        }
        let whole = from(12.5, Pass::Single);
        let seeks = "-itsoffset -1.409999 -protocol_whitelist file -i /in/clip.mov -ss 12.500 -t 2.000 ";
        assert!(whole.contains(seeks), "{whole}");
    }

    #[test]
    fn untrimmed_jobs_do_not_seek() {
        let cmd = render(&source(), None, &EncodeOptions::default(), "libx264", Pass::Single);
        assert!(!cmd.contains("-ss") && !cmd.contains(" -t "), "{cmd}");
    }

    #[test]
    fn hevc_in_mp4_gets_the_apple_tag() {
        let options = EncodeOptions { codec: Codec::Hevc, ..Default::default() };
        let cmd = render(&source(), None, &options, "hevc_nvenc", Pass::Single);
        assert!(cmd.contains("-c:v hevc_nvenc -pix_fmt yuv420p -profile:v main"), "{cmd}");
        assert!(cmd.contains("-preset p4 -tune hq"), "{cmd}");
        assert!(cmd.contains("-tag:v hvc1"), "{cmd}");
    }

    #[test]
    fn svt_av1_gets_no_peak_rate() {
        let options = EncodeOptions {
            codec: Codec::Av1,
            container: Container::Mkv,
            audio: AudioChoice::Opus,
            ..Default::default()
        };
        let cmd = render(&source(), None, &options, "libsvtav1", Pass::Single);
        assert!(!cmd.contains("-maxrate"), "{cmd}");
        assert!(cmd.contains("-svtav1-params undershoot-pct=5"), "{cmd}");
        assert!(cmd.contains("-preset 8"), "{cmd}");
        assert!(cmd.contains("-c:a libopus"), "{cmd}");
        assert!(!cmd.contains("movflags"), "{cmd}");
    }

    #[test]
    fn constant_quality_uses_the_encoders_own_rate_control() {
        let options = EncodeOptions { cq: Some(23), ..Default::default() };
        let x264 = render(&source(), None, &options, "libx264", Pass::Single);
        assert!(x264.contains(" -crf 23 "), "{x264}");
        assert!(!x264.contains(" -b:v ") && !x264.contains(" -maxrate "), "{x264}");

        let options = EncodeOptions { codec: Codec::Hevc, cq: Some(23), ..Default::default() };
        let x265 = render(&source(), None, &options, "libx265", Pass::Single);
        assert!(x265.contains(" -crf 23 "), "{x265}");
        assert!(!x265.contains(" -b:v "), "{x265}");

        let options = EncodeOptions { cq: Some(23), ..Default::default() };
        let nvenc = render(&source(), None, &options, "h264_nvenc", Pass::Single);
        assert!(nvenc.contains(" -rc vbr -cq 23 -b:v 0 "), "{nvenc}");
        let vaapi = render(&source(), None, &options, "h264_vaapi", Pass::Single);
        assert!(vaapi.contains(" -rc_mode CQP -qp 23 "), "{vaapi}");

        let options =
            EncodeOptions { codec: Codec::Av1, container: Container::Mkv, cq: Some(35), ..Default::default() };
        let svt = render(&source(), None, &options, "libsvtav1", Pass::Single);
        assert!(svt.contains(" -crf 35 -b:v 0 "), "{svt}");
        assert!(!svt.contains("undershoot-pct"), "{svt}");

        assert!(supports_cq(find("libx264").unwrap()));
        assert!(!supports_cq(find("h264_qsv").unwrap()));
        assert!(!supports_cq(find("av1_vaapi").unwrap()));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn vaapi_and_qsv_upload_frames_to_the_chosen_device() {
        let options = EncodeOptions { target_mb: 3.0, ..Default::default() };
        let cmd = render(&source(), None, &options, "h264_vaapi", Pass::Single);
        assert!(
            cmd.starts_with(
                "-y -init_hw_device vaapi=va:/dev/dri/renderD129 -filter_hw_device va -protocol_whitelist file -i"
            ),
            "{cmd}"
        );
        // The planner picks the size; this checks only what VAAPI adds after it.
        assert!(cmd.contains("-vf scale="), "{cmd}");
        assert!(cmd.contains(":flags=bicubic,format=nv12|vaapi,hwupload -c:v h264_vaapi -b:v"), "{cmd}");

        let ten_bit = MediaInfo { pixel_format: Some("yuv420p10le".into()), ..source() };
        let options = EncodeOptions { codec: Codec::Hevc, ..Default::default() };
        let cmd = render(&ten_bit, None, &options, "hevc_qsv", Pass::Single);
        assert!(cmd.contains("-init_hw_device qsv=hw@va -filter_hw_device hw"), "{cmd}");
        assert!(cmd.contains("format=p010le,hwupload=extra_hw_frames=64 -c:v hevc_qsv -profile:v main10"), "{cmd}");
    }

    #[test]
    fn hdr_is_tone_mapped_first_and_tagged_as_ordinary_colour() {
        let hdr = MediaInfo {
            pixel_format: Some("yuv420p10le".into()),
            hdr: Some(crate::probe::Hdr::Pq),
            width: 3840,
            height: 2160,
            display_width: 3840,
            display_height: 2160,
            ..source()
        };
        let cmd = render(&hdr, None, &EncodeOptions::default(), "libx264", Pass::Single);
        assert!(cmd.contains(&format!("-vf {TONE_MAP},scale=")), "tone mapping comes before scaling: {cmd}");
        assert!(cmd.contains("-colorspace bt709 -color_primaries bt709 -color_trc bt709"), "{cmd}");

        // Tone mapping makes 8-bit frames, so QSV's HEVC gets nv12, not p010.
        let options = EncodeOptions { codec: Codec::Hevc, ..Default::default() };
        let cmd = render(&hdr, None, &options, "hevc_qsv", Pass::Single);
        assert!(cmd.contains("format=nv12") && !cmd.contains("p010le"), "{cmd}");
        assert!(!cmd.contains("main10"), "{cmd}");

        // Ordinary sources are left alone.
        let cmd = render(&source(), None, &EncodeOptions::default(), "libx264", Pass::Single);
        assert!(!cmd.contains("zscale") && !cmd.contains("-color_trc"), "{cmd}");
    }

    #[test]
    fn two_pass_commands() {
        let options = EncodeOptions { effort: Effort::Max, ..Default::default() };
        assert!(uses_two_passes(find("libx264").unwrap(), &options));
        assert!(!uses_two_passes(find("h264_nvenc").unwrap(), &options));
        let first = render(&source(), None, &options, "libx264", Pass::First);
        assert!(first.ends_with("-pass 1 -an -sn -dn -progress pipe:1 -nostats -f null -"), "{first}");
        let second = render(&source(), None, &options, "libx265", Pass::Second);
        assert!(second.contains("-preset slower -x265-params pass=2"), "{second}");
    }

    #[test]
    fn muted_and_audio_only() {
        let options = EncodeOptions { audio: AudioChoice::None, ..Default::default() };
        let cmd = render(&source(), None, &options, "libx264", Pass::Single);
        assert!(cmd.contains(" -an "), "{cmd}");

        let options = EncodeOptions { audio_only: true, audio: AudioChoice::Aac, ..Default::default() };
        let cmd = render(&source(), None, &options, "libx264", Pass::Single);
        assert!(cmd.contains("-map 0:a:0 -vn -sn -dn -c:a aac -b:a 128k"), "{cmd}");
        assert!(!cmd.contains("-c:v"), "{cmd}");
    }

    #[test]
    fn separate_game_and_mic_tracks_are_mixed() {
        let recording = MediaInfo { audio_tracks: 2, ..source() };
        let cmd = render(&recording, None, &EncodeOptions::default(), "libx264", Pass::Single);
        let graph = "-filter_complex [0:a:0]aresample=async=1:first_pts=0,aformat=channel_layouts=stereo[a0];\
                     [0:a:1]aresample=async=1:first_pts=0,aformat=channel_layouts=stereo[a1];\
                     [a0][a1]amix=inputs=2:duration=longest:normalize=0,alimiter=limit=0.95:level=false[mix] \
                     -map [mix] -c:a aac -b:a 128k";
        assert!(cmd.contains(graph), "{cmd}");
        assert!(cmd.contains("-map 0:V:0"), "{cmd}");
        assert!(!cmd.contains("0:a:0?"), "{cmd}");

        // Sound-only output mixes the same way.
        let options = EncodeOptions { audio_only: true, ..Default::default() };
        let cmd = render(&recording, None, &options, "libx264", Pass::Single);
        assert!(cmd.contains("amix=inputs=2"), "{cmd}");
        assert!(cmd.contains("-map [mix] -vn -sn -dn -c:a aac"), "{cmd}");

        // Switched off: the first track only, as before.
        let options = EncodeOptions { mix_audio: false, ..Default::default() };
        let cmd = render(&recording, None, &options, "libx264", Pass::Single);
        assert!(!cmd.contains("-filter_complex"), "{cmd}");
        assert!(cmd.contains("-map 0:a:0? -c:a aac"), "{cmd}");

        // The first pass of a two-pass encode has no sound at all.
        let cmd = render(&recording, None, &EncodeOptions::default(), "libx264", Pass::First);
        assert!(!cmd.contains("-filter_complex"), "{cmd}");

        // One track: nothing to mix.
        let cmd = render(&source(), None, &EncodeOptions::default(), "libx264", Pass::Single);
        assert!(!cmd.contains("-filter_complex"), "{cmd}");

        // A track FFmpeg can't decode is never mapped, wherever it is.
        let gap = MediaInfo { audio_tracks: 2, unreadable_audio: vec![1], ..source() };
        let cmd = render(&gap, None, &EncodeOptions::default(), "libx264", Pass::Single);
        assert!(cmd.contains("[a0][a2]amix=inputs=2:") && !cmd.contains("0:a:1"), "{cmd}");
        let second = MediaInfo { unreadable_audio: vec![0], ..source() };
        let cmd = render(&second, None, &EncodeOptions::default(), "libx264", Pass::Single);
        assert!(cmd.contains("-map 0:a:1? -c:a aac") && !cmd.contains("-filter_complex"), "{cmd}");
        let none = MediaInfo { has_audio: false, audio_tracks: 0, unreadable_audio: vec![0], ..source() };
        let cmd = render(&none, None, &EncodeOptions::default(), "libx264", Pass::Single);
        assert!(cmd.contains(" -an ") && !cmd.contains("0:a:"), "{cmd}");
    }
}
