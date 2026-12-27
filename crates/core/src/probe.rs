//! Reading a file's facts with FFprobe.

#[cfg(feature = "engine")]
use std::{path::Path, time::Duration};

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(feature = "engine")]
use crate::command::Lead;
#[cfg(feature = "engine")]
use crate::error::{Error, Result};
#[cfg(feature = "engine")]
use crate::ffmpeg::{self, Tools};
#[cfg(any(feature = "engine", test))]
use crate::job::Track;

/// What the planner and the UI need to know about a source file.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MediaInfo {
    /// Length in seconds.
    pub duration: f64,
    /// File size in bytes.
    pub size_bytes: u64,
    pub has_video: bool,
    pub has_audio: bool,
    /// Coded size, before rotation metadata is applied.
    pub width: u32,
    pub height: u32,
    /// Size as a player shows it (rotation applied).
    pub display_width: u32,
    pub display_height: u32,
    /// Clockwise rotation a player applies: 0, 90, 180 or 270.
    pub rotation: u32,
    pub fps: Option<f64>,
    pub video_codec: Option<String>,
    pub pixel_format: Option<String>,
    pub video_kbps: Option<f64>,
    pub audio_codec: Option<String>,
    pub audio_kbps: Option<f64>,
    pub audio_channels: Option<u32>,
    /// How many audio tracks can be used. OBS and the NVIDIA app can record
    /// the microphone on a track of its own; the facts above describe the
    /// first of them.
    #[serde(default)]
    pub audio_tracks: u32,
    /// The audio tracks this FFmpeg has no decoder for, by their place among
    /// the file's audio tracks. Left out of everything above.
    #[serde(default)]
    pub unreadable_audio: Vec<u32>,
    /// High dynamic range, from the video's transfer characteristics.
    #[serde(default)]
    pub hdr: Option<Hdr>,
    /// What the clock of an MPEG stream (.ts, .m2ts, .mts, .mpg, .vob) says at
    /// its beginning. FFmpeg's seek can land past the keyframe a trim needs
    /// there (see `lead`). Only the engine asks.
    #[serde(skip)]
    pub mpeg_clock: Option<f64>,
}

/// The two HDR kinds phones, consoles and capture tools record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Hdr {
    /// HDR10 and Dolby Vision's base layer (SMPTE ST 2084).
    Pq,
    /// Hybrid log-gamma: iPhones, broadcast (ARIB STD-B67).
    Hlg,
}

impl Hdr {
    pub fn label(self) -> &'static str {
        match self {
            Hdr::Pq => "HDR10 (PQ)",
            Hdr::Hlg => "HLG",
        }
    }
}

impl MediaInfo {
    /// The places of the usable audio tracks among all of them, for `0:a:N`.
    pub fn sound_tracks(&self) -> Vec<u32> {
        let all = self.audio_tracks + self.unreadable_audio.len() as u32;
        (0..all).filter(|track| !self.unreadable_audio.contains(track)).collect()
    }

    /// True for 10-bit and deeper sources.
    pub fn is_high_bit_depth(&self) -> bool {
        self.pixel_format.as_deref().map(|p| ["10", "12", "14", "16"].iter().any(|d| p.contains(d))).unwrap_or(false)
    }
}

#[cfg(feature = "engine")]
async fn ask(tools: &Tools, path: &Path, seconds: u64, args: &[&str]) -> Result<String> {
    let mut cmd = tools.ffprobe();
    cmd.args(crate::command::LOCAL_ONLY).args(["-v", "error"]).args(args).arg(path);
    let out = ffmpeg::run(&mut cmd, Duration::from_secs(seconds)).await?;
    if !out.ok {
        return Err(Error::Unreadable(path.to_path_buf(), ffmpeg::tail(&out.stderr, 2)));
    }
    Ok(out.stdout)
}

#[cfg(feature = "engine")]
async fn facts(tools: &Tools, path: &Path) -> Result<Value> {
    let text = ask(tools, path, 30, &["-print_format", "json", "-show_format", "-show_streams"]).await?;
    json(&text).map_err(|e| Error::Unreadable(path.to_path_buf(), e))
}

/// Runs FFprobe on `path`.
#[cfg(feature = "engine")]
pub async fn probe(tools: &Tools, path: &Path) -> Result<MediaInfo> {
    let root = facts(tools, path).await?;
    let mut unreadable = Vec::new();
    for track in without_decoder(&root) {
        if !decodes(tools, path, track).await {
            unreadable.push(track);
        }
    }
    let mut info = read(&root, unreadable).map_err(|e| Error::Unreadable(path.to_path_buf(), e))?;
    if info.size_bytes == 0 {
        info.size_bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    }
    Ok(info)
}

/// Whether FFmpeg can decode the start of an audio track. Only a clear "no"
/// counts: a check that didn't run or finish must not cost a clip its sound.
// shortcut: only tracks `without_decoder` suspects are tried, so one whose decoder opens and then fails on every packet still fails the job; try every track if that turns up.
#[cfg(feature = "engine")]
async fn decodes(tools: &Tools, path: &Path, track: u32) -> bool {
    let mut cmd = tools.ffmpeg();
    cmd.args(["-v", "error"]).args(crate::command::LOCAL_ONLY).arg("-i").arg(path);
    cmd.args(["-map", &format!("0:a:{track}"), "-t", "0.1", "-f", "null", "-"]);
    ffmpeg::run(&mut cmd, Duration::from_secs(15)).await.map_or(true, |out| out.ok)
}

/// A packet of a file, in seconds by the file's own clock.
#[cfg(any(feature = "engine", test))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Packet {
    /// `None` for subtitles, data and, in [`Held`], tracks that aren't kept.
    pub track: Option<Track>,
    pub stream: u32,
    pub start: f64,
    pub end: f64,
}

/// Lists a file's packets, all or those of an `interval` (FFprobe's words).
#[cfg(feature = "engine")]
async fn packets(tools: &Tools, path: &Path, interval: Option<&str>) -> Result<Vec<Packet>> {
    let entries = "packet=codec_type,stream_index,pts_time,dts_time,duration_time";
    let mut args = vec!["-show_entries", entries, "-of", "csv"];
    if let Some(interval) = interval {
        args.extend(["-read_intervals", interval]);
    }
    Ok(read_packets(&ask(tools, path, 120, &args).await?))
}

#[cfg(any(feature = "engine", test))]
fn read_packets(text: &str) -> Vec<Packet> {
    text.lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.trim().split(',').collect();
            let [_, kind, stream, pts, dts, length, ..] = fields[..] else { return None };
            // AVI and MPEG state only when a packet is decoded.
            let start: f64 = pts.parse().or_else(|_| dts.parse()).ok()?;
            let track = match kind {
                "video" => Some(Track::Picture),
                "audio" => Some(Track::Sound),
                _ => None,
            };
            let end = start + length.parse().unwrap_or(0.0);
            Some(Packet { track, stream: stream.parse().ok()?, start, end })
        })
        .collect()
}

/// Where a result's picture and sound end, and its picture begins, in seconds.
/// Zero for one it doesn't have.
#[cfg(any(feature = "engine", test))]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Ends {
    pub begins: f64,
    pub picture: f64,
    pub sound: f64,
}

/// Asks where a result ends, by its packets, not by the length it states:
/// FFprobe gives an empty track the file's length, and an MP4 with B-frames
/// states its picture short when the last frames follow a still.
#[cfg(feature = "engine")]
pub(crate) async fn ends(tools: &Tools, path: &Path) -> Result<Ends> {
    Ok(last_ends(&packets(tools, path, None).await?))
}

#[cfg(any(feature = "engine", test))]
fn last_ends(packets: &[Packet]) -> Ends {
    let end = |track| packets.iter().filter(|p| p.track == Some(track)).fold(0.0, |last: f64, p| last.max(p.end));
    let begins = packets.iter().filter(|p| p.track == Some(Track::Picture)).map(|p| p.start).reduce(f64::min);
    Ends { begins: begins.unwrap_or(0.0), picture: end(Track::Picture), sound: end(Track::Sound) }
}

/// What a source states and really holds around the place where a result's
/// track ends, in seconds from the start of the part kept.
#[cfg(any(feature = "engine", test))]
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Held {
    pub picture: Stated,
    pub sound: Stated,
    pub packets: Vec<Packet>,
}

/// Where a source says a track ends, if it does.
#[cfg(any(feature = "engine", test))]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Stated {
    pub end: Option<f64>,
}

/// Looks at a source `from..until`, seconds into the part kept, which begins
/// at `start`. `sound` holds the places of the audio tracks kept.
#[cfg(feature = "engine")]
pub(crate) async fn held(tools: &Tools, path: &Path, sound: &[u32], start: f64, from: f64, until: f64) -> Result<Held> {
    let root = facts(tools, path).await?;
    let clock = root.pointer("/format/start_time").and_then(num).unwrap_or(0.0) + start;
    // It has an end, or FFprobe 9.0 now and then lists nothing and reports success.
    let interval = format!("{}%{:.3}", since(start + from), clock + until);
    Ok(read_held(&root, sound, clock, packets(tools, path, Some(&interval)).await?))
}

/// `clock` is where the part kept begins by the file's own clock.
#[cfg(any(feature = "engine", test))]
fn read_held(root: &Value, sound: &[u32], clock: f64, mut packets: Vec<Packet>) -> Held {
    let streams = root.get("streams").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    let picture: Vec<&Value> = streams.iter().filter(|s| is_kind(s, "video") && !is_cover(s)).take(1).collect();
    let audio = (0..).zip(streams.iter().filter(|s| is_kind(s, "audio")));
    let sound: Vec<&Value> = audio.filter(|(place, _)| sound.contains(place)).map(|(_, s)| s).collect();
    let stated = |kept: &[&Value]| {
        let start = |stream: &Value| stream.get("start_time").and_then(num);
        let end = |stream: &Value| {
            // Matroska states a track's end in a tag.
            let tag = || stream.pointer("/tags/DURATION").and_then(Value::as_str).and_then(crate::timecode::parse);
            stream.get("duration").and_then(num).map(|length| start(stream).unwrap_or(0.0) + length).or_else(tag)
        };
        Stated { end: kept.iter().filter_map(|s| end(s)).reduce(f64::max).map(|t| t - clock) }
    };
    let is_kept =
        |stream: u32| picture.iter().chain(&sound).any(|s| s.get("index").and_then(num) == Some(f64::from(stream)));
    for packet in &mut packets {
        packet.start -= clock;
        packet.end -= clock;
        packet.track = packet.track.filter(|_| is_kept(packet.stream));
    }
    Held { picture: stated(&picture), sound: stated(&sound), packets }
}

/// The beginning of an interval in FFprobe's words, in seconds from the file's
/// own. None for the very beginning: a seek there skips the keyframe that an
/// MP4 cut without encoding has before it.
#[cfg(feature = "engine")]
fn since(from: f64) -> String {
    if from < 0.001 {
        String::new()
    } else {
        format!("+{from:.3}")
    }
}

/// When the next `count` frames `from` a moment on are shown, in seconds from
/// the file's beginning. The very first says when the picture begins: FFprobe
/// states 0 for an MKV or a `.ts` whose picture begins later than it looked.
#[cfg(feature = "engine")]
pub(crate) async fn frames(tools: &Tools, path: &Path, from: f64, count: u32) -> Option<Vec<f64>> {
    let interval = format!("{}%+#{count}", since(from));
    let entries = "format=start_time:packet=codec_type,stream_index,pts_time,dts_time,duration_time";
    let args = ["-select_streams", "V:0", "-show_entries", entries, "-of", "csv", "-read_intervals", &interval];
    let listed = ask(tools, path, 120, &args).await.ok()?;
    let clock = listed.lines().find_map(|line| line.trim().strip_prefix("format,")?.parse().ok()).unwrap_or(0.0);
    Some(read_packets(&listed).iter().map(|packet| packet.start - clock).collect())
}

/// Where to start decoding an MPEG stream to show it from `start`. FFmpeg
/// seeks to the packet at the time asked for there, not to a keyframe before
/// it: nothing can be decoded from there to the next keyframe, or at all after
/// the last. So the keyframe is looked for in the packets, further back each
/// time. With none found the lead is all of `start`: decoding from the
/// beginning is slow and never wrong. None if FFprobe gives no answer.
#[cfg(feature = "engine")]
pub(crate) async fn lead(tools: &Tools, path: &Path, start: f64) -> Option<Lead> {
    let (mut back, mut found) = (10.0, None);
    loop {
        let from = (start - back).max(0.0);
        let interval = format!("+{from:.3}%+{:.3}", start - from);
        let args = ["-select_streams", "V:0", "-show_entries", "format=start_time:packet=dts_time,flags", "-of", "csv"];
        let Ok(listed) = ask(tools, path, 120, &[&args[..], &["-read_intervals", &interval]].concat()).await else {
            return found;
        };
        let (clock, seconds) = read_lead(&listed, start);
        found = Some(Lead { seconds: seconds.unwrap_or(start), clock });
        if seconds.is_some() || from == 0.0 {
            return found;
        }
        back *= 4.0;
    }
}

/// The file's clock, and how far before `start` to begin: at the last keyframe
/// but one, since a picture without whole keyframes (intra refresh) is built up
/// from one to the next. By decoding time, the only one an MPEG program stream
/// gives each packet. Half a second covers how far that is ahead of the time
/// shown, and then the seek.
#[cfg(any(feature = "engine", test))]
fn read_lead(text: &str, start: f64) -> (f64, Option<f64>) {
    let clock = text.lines().find_map(|line| line.trim().strip_prefix("format,")?.parse().ok()).unwrap_or(0.0);
    let keyframes: Vec<f64> = text
        .lines()
        .filter_map(|line| {
            let (time, flags) = line.strip_prefix("packet,")?.split_once(',')?;
            let time = time.parse::<f64>().ok()? - clock;
            (flags.starts_with('K') && time <= start - 0.5).then_some(time)
        })
        .collect();
    let keyframe = keyframes.len().checked_sub(2).map(|i| keyframes[i]);
    // Whole milliseconds, as FFmpeg is given them, so both seeks add up to `start`.
    (clock, keyframe.map(|at| (((start - at + 0.5) * 1000.0).ceil() / 1000.0).min(start)))
}

fn is_cover(stream: &Value) -> bool {
    stream.pointer("/disposition/attached_pic").and_then(Value::as_i64) == Some(1)
}

fn is_kind(stream: &Value, kind: &str) -> bool {
    stream.get("codec_type").and_then(Value::as_str) == Some(kind)
}

/// The audio tracks FFprobe gives no sample format for, which is what it does
/// when it has no decoder for one, such as `apac`. It can name a codec it
/// can't decode, so the name says nothing. Only a suspicion: `decodes`
/// settles it.
#[cfg(any(feature = "engine", test))]
fn without_decoder(root: &Value) -> Vec<u32> {
    let streams = root.get("streams").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    (0..)
        .zip(streams.iter().filter(|s| is_kind(s, "audio")))
        .filter(|(_, s)| matches!(s.get("sample_fmt").and_then(Value::as_str), None | Some("unknown")))
        .map(|(track, _)| track)
        .collect()
}

fn num(value: &Value) -> Option<f64> {
    match value {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok(),
        _ => None,
    }
    .filter(|v| v.is_finite())
}

/// `30000/1001` → 29.97. Rejects `0/0` and absurd values.
pub fn parse_rate(text: &str) -> Option<f64> {
    let fps = match text.split_once('/') {
        Some((n, d)) => {
            let (n, d): (f64, f64) = (n.trim().parse().ok()?, d.trim().parse().ok()?);
            if d == 0.0 {
                return None;
            }
            n / d
        }
        None => text.trim().parse().ok()?,
    };
    (fps.is_finite() && fps > 0.0 && fps <= 1000.0).then_some(fps)
}

fn rotation_of(stream: &Value) -> u32 {
    let mut degrees: Option<f64> = None;
    if let Some(list) = stream.get("side_data_list").and_then(Value::as_array) {
        for item in list {
            if let Some(r) = item.get("rotation").and_then(num) {
                // The display matrix stores counter-clockwise degrees.
                degrees = Some(-r);
            }
        }
    }
    if degrees.is_none() {
        degrees = stream.pointer("/tags/rotate").and_then(num);
    }
    let d = degrees.unwrap_or(0.0).rem_euclid(360.0);
    // Snap to the nearest quarter turn.
    (((d / 90.0).round() as u32) % 4) * 90
}

/// Parses FFprobe's JSON. Kept separate from the process call so it can be
/// tested with canned output.
pub fn parse(text: &str) -> std::result::Result<MediaInfo, String> {
    read(&json(text)?, Vec::new())
}

fn json(text: &str) -> std::result::Result<Value, String> {
    serde_json::from_str(text).map_err(|e| format!("FFprobe output was not JSON ({e})"))
}

fn read(root: &Value, unreadable_audio: Vec<u32>) -> std::result::Result<MediaInfo, String> {
    let empty = Vec::new();
    let streams = root.get("streams").and_then(Value::as_array).unwrap_or(&empty);
    let format = root.get("format").cloned().unwrap_or(Value::Null);

    let video = streams.iter().find(|s| is_kind(s, "video") && !is_cover(s));
    let sound: Vec<&Value> = (0..)
        .zip(streams.iter().filter(|s| is_kind(s, "audio")))
        .filter(|(track, _)| !unreadable_audio.contains(track))
        .map(|(_, s)| s)
        .collect();
    let audio = sound.first().copied();

    let mut info = MediaInfo {
        has_video: video.is_some(),
        has_audio: audio.is_some(),
        audio_tracks: sound.len() as u32,
        unreadable_audio,
        size_bytes: format.get("size").and_then(num).map(|v| v as u64).unwrap_or(0),
        mpeg_clock: matches!(format.get("format_name").and_then(Value::as_str), Some("mpegts" | "mpeg"))
            .then(|| format.get("start_time").and_then(num).unwrap_or(0.0)),
        ..MediaInfo::default()
    };

    info.duration = format
        .get("duration")
        .and_then(num)
        .or_else(|| video.and_then(|v| v.get("duration")).and_then(num))
        .or_else(|| audio.and_then(|a| a.get("duration")).and_then(num))
        .filter(|d| *d > 0.0)
        .unwrap_or(0.0);

    if let Some(a) = audio {
        info.audio_codec = a.get("codec_name").and_then(Value::as_str).map(str::to_string);
        info.audio_kbps = a.get("bit_rate").and_then(num).map(|b| b / 1000.0).filter(|b| *b > 0.0);
        info.audio_channels = a.get("channels").and_then(num).map(|c| c as u32);
    }

    if let Some(v) = video {
        info.width = v.get("width").and_then(num).unwrap_or(0.0) as u32;
        info.height = v.get("height").and_then(num).unwrap_or(0.0) as u32;
        info.rotation = rotation_of(v);
        let turned = info.rotation == 90 || info.rotation == 270;
        info.display_width = if turned { info.height } else { info.width };
        info.display_height = if turned { info.width } else { info.height };
        info.video_codec = v.get("codec_name").and_then(Value::as_str).map(str::to_string);
        info.pixel_format = v.get("pix_fmt").and_then(Value::as_str).map(str::to_string);
        info.hdr = match v.get("color_transfer").and_then(Value::as_str) {
            Some("smpte2084") => Some(Hdr::Pq),
            Some("arib-std-b67") => Some(Hdr::Hlg),
            _ => None,
        };
        info.fps = ["avg_frame_rate", "r_frame_rate"]
            .iter()
            .filter_map(|k| v.get(*k).and_then(Value::as_str))
            .find_map(parse_rate);
        info.video_kbps = v.get("bit_rate").and_then(num).map(|b| b / 1000.0).filter(|b| *b > 0.0).or_else(|| {
            // Matroska and friends only report a container bitrate.
            let total = format.get("bit_rate").and_then(num)? / 1000.0;
            let rest = total - info.audio_kbps.unwrap_or(0.0);
            (rest > 0.0).then_some(rest)
        });
    }

    if !info.has_video && !info.has_audio {
        return Err(if info.unreadable_audio.is_empty() {
            "it has no video or audio streams".into()
        } else {
            "it has no video, and FFmpeg can't decode its sound".into()
        });
    }
    Ok(info)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rates() {
        assert_eq!(parse_rate("30/1"), Some(30.0));
        assert!((parse_rate("30000/1001").unwrap() - 29.97).abs() < 0.01);
        assert_eq!(parse_rate("0/0"), None);
        assert_eq!(parse_rate("90000/1"), None);
    }

    #[test]
    fn phone_video_with_rotation() {
        let json = r#"{
          "streams": [
            {"codec_type":"video","codec_name":"hevc","width":1920,"height":1080,"pix_fmt":"yuv420p10le",
             "avg_frame_rate":"60/1","r_frame_rate":"60/1","bit_rate":"12000000",
             "side_data_list":[{"side_data_type":"Display Matrix","rotation":-90}]},
            {"codec_type":"audio","codec_name":"aac","bit_rate":"192000","channels":2}
          ],
          "format": {"duration":"12.5","size":"19000000","bit_rate":"12200000"}
        }"#;
        let info = parse(json).unwrap();
        assert_eq!(info.rotation, 90);
        assert_eq!((info.display_width, info.display_height), (1080, 1920));
        assert_eq!(info.fps, Some(60.0));
        assert_eq!(info.video_kbps, Some(12000.0));
        assert_eq!(info.audio_kbps, Some(192.0));
        assert_eq!(info.audio_tracks, 1);
        assert!(info.is_high_bit_depth());
        assert_eq!(info.duration, 12.5);
    }

    #[test]
    fn hdr_is_read_from_the_transfer_characteristics() {
        let with = |transfer: &str| {
            let json = format!(
                r#"{{"streams":[{{"codec_type":"video","codec_name":"hevc","width":3840,"height":2160,"pix_fmt":"yuv420p10le","color_transfer":"{transfer}"}}],"format":{{"duration":"5"}}}}"#
            );
            parse(&json).unwrap().hdr
        };
        assert_eq!(with("smpte2084"), Some(Hdr::Pq));
        assert_eq!(with("arib-std-b67"), Some(Hdr::Hlg));
        assert_eq!(with("bt709"), None);
        // An NVIDIA app recording: 10-bit is not HDR by itself.
        assert_eq!(with("unknown"), None);
    }

    #[test]
    fn a_track_without_a_decoder_is_left_out() {
        // The first is what FFprobe 9 says of a track marked `apac`.
        let root = json(
            r#"{
          "streams": [
            {"codec_type":"video","codec_name":"h264","width":1920,"height":1080,"sample_fmt":null},
            {"codec_type":"audio","codec_name":"apple_apac","bit_rate":"400000","channels":4},
            {"codec_type":"audio","codec_name":"aac","sample_fmt":"fltp","bit_rate":"192000","channels":2},
            {"codec_type":"audio","sample_fmt":"unknown","channels":4},
            {"codec_type":"audio","codec_name":"aac","sample_fmt":"fltp","bit_rate":"96000","channels":1}
          ],
          "format": {"duration":"30.0","size":"150000000"}
        }"#,
        )
        .unwrap();
        assert_eq!(without_decoder(&root), [0, 2]);
        let info = read(&root, vec![0, 2]).unwrap();
        assert!(info.has_audio);
        assert_eq!((info.audio_tracks, info.sound_tracks()), (2, vec![1, 3]));
        assert_eq!((info.audio_codec.as_deref(), info.audio_channels), (Some("aac"), Some(2)), "the first usable one");

        let silent = read(&root, vec![0, 1, 2, 3]).unwrap();
        assert!(!silent.has_audio);
        assert_eq!((silent.audio_tracks, silent.sound_tracks().len()), (0, 0));

        let sound_alone = json(r#"{"streams":[{"codec_type":"audio","codec_name":"apple_apac"}]}"#).unwrap();
        assert!(read(&sound_alone, vec![0]).unwrap_err().contains("can't decode its sound"));
    }

    #[test]
    fn game_and_microphone_on_separate_tracks() {
        // How OBS and the NVIDIA app record when the mic is kept apart.
        let json = r#"{
          "streams": [
            {"codec_type":"video","codec_name":"h264","width":1920,"height":1080,"avg_frame_rate":"60/1"},
            {"codec_type":"audio","codec_name":"aac","bit_rate":"192000","channels":2},
            {"codec_type":"audio","codec_name":"aac","bit_rate":"96000","channels":1}
          ],
          "format": {"duration":"30.0","size":"150000000"}
        }"#;
        let info = parse(json).unwrap();
        assert_eq!(info.audio_tracks, 2);
        // The other facts describe the first track.
        assert_eq!(info.audio_channels, Some(2));
        assert_eq!(info.audio_kbps, Some(192.0));
    }

    #[test]
    fn mkv_without_stream_bitrate_and_cover_art() {
        let json = r#"{
          "streams": [
            {"codec_type":"video","codec_name":"mjpeg","width":600,"height":600,"disposition":{"attached_pic":1}},
            {"codec_type":"video","codec_name":"h264","width":1280,"height":720,"pix_fmt":"yuv420p","avg_frame_rate":"0/0","r_frame_rate":"24/1"},
            {"codec_type":"audio","codec_name":"opus","channels":2}
          ],
          "format": {"duration":"100.0","size":"5000000","bit_rate":"400000"}
        }"#;
        let info = parse(json).unwrap();
        assert_eq!(info.video_codec.as_deref(), Some("h264"));
        assert_eq!((info.width, info.height), (1280, 720));
        assert_eq!(info.fps, Some(24.0));
        assert_eq!(info.video_kbps, Some(400.0));
        assert_eq!(info.rotation, 0);
    }

    #[test]
    fn packets_say_where_a_result_ends() {
        let text = "packet,video,0,4.9,4.8,0.1\npacket,video,0,11.9,4.9,0.1,\npacket,audio,1,N/A,11.5,0.5\r\npacket,data,2,0.0,0.0,20.0\npacket,video,0,N/A,N/A,N/A\nformat,1.4\n";
        let packets = read_packets(text);
        assert_eq!(packets.len(), 4, "one without a time is left out: {packets:?}");
        assert_eq!(last_ends(&packets), Ends { begins: 4.9, picture: 12.0, sound: 12.0 });
        assert_eq!(last_ends(&packets[..2]).sound, 0.0, "no sound");
        assert_eq!(last_ends(&read_packets("")), Ends::default());
    }

    #[test]
    fn a_source_says_what_it_states_and_holds_of_the_kept_tracks() {
        let root = json(
            r#"{"streams":[
            {"index":0,"codec_type":"video","duration":"50.0","disposition":{"attached_pic":1}},
            {"index":1,"codec_type":"video","start_time":"1.5","duration":"8.0"},
            {"index":2,"codec_type":"audio","start_time":"1.0","tags":{"DURATION":"00:00:13.000000000"}},
            {"index":3,"codec_type":"audio","start_time":"1.0","duration":"40.0"},
            {"index":4,"codec_type":"video","duration":"60.0"}]}"#,
        )
        .unwrap();
        let listed = read_packets(
            "packet,video,1,9.4,9.4,0.1\npacket,audio,2,12.5,12.5,0.5\npacket,audio,3,30,30,1\npacket,video,4,30,30,1",
        );
        // The part kept begins two seconds in, and the file's clock at one.
        let held = read_held(&root, &[0], 3.0, listed.clone());
        assert_eq!(held.picture, Stated { end: Some(6.5) });
        assert_eq!(held.sound, Stated { end: Some(10.0) });
        assert_eq!(
            held.packets.iter().map(|p| p.track).collect::<Vec<_>>(),
            [Some(Track::Picture), Some(Track::Sound), None, None]
        );
        assert_eq!((held.packets[1].start, held.packets[1].end), (9.5, 10.0));
        assert_eq!(read_held(&root, &[0, 1], 3.0, listed).sound.end, Some(38.0), "mixed, the longest counts");
        let silent = json(r#"{"streams":[{"index":0,"codec_type":"video"}]}"#).unwrap();
        assert_eq!(read_held(&silent, &[], 0.0, Vec::new()), Held::default(), "FLV states no track's length");
    }

    #[test]
    fn the_seek_goes_back_to_a_keyframe_the_picture_can_be_decoded_from() {
        // A transport stream: its clock begins at 1.4 s.
        let ts = "packet,4.4,K__,\npacket,4.433333,___,\npacket,7.4,K__,\r\npacket,10.4,K__,\npacket,13.4,K__,\nformat,1.4\n";
        assert_eq!(read_lead(ts, 12.5), (1.4, Some(4.0)), "the last but one, at 9 s, and half a second");
        assert_eq!(read_lead(ts, 12.25), (1.4, Some(6.75)), "one just before may be shown after it");
        assert_eq!(read_lead(ts, 6.5), (1.4, Some(4.0)));
        assert_eq!(read_lead(ts, 5.0), (1.4, None), "only one: a refreshed picture isn't whole yet");
        assert_eq!(read_lead("packet,0.2,K__\npacket,0.4,K__\n", 1.0), (0.0, Some(1.0)), "never past the beginning");
        assert_eq!(read_lead("packet,N/A,K__\npacket,N/A,K__\nformat,0.523311\n", 12.5), (0.523311, None));
        let ps = "packet,3.4333,K__\npacket,6.4333,K__\nformat,0.5\n";
        assert_eq!(read_lead(ps, 12.5), (0.5, Some(10.067)), "whole milliseconds");
        assert_eq!(read_lead("", 12.5), (0.0, None));
    }

    #[test]
    fn only_mpeg_streams_seek_late() {
        let late = |name: &str| {
            let format = format!(r#"{{"format_name":"{name}","start_time":"1.400000"}}"#);
            parse(&format!(r#"{{"streams":[{{"codec_type":"video"}}],"format":{format}}}"#)).unwrap().mpeg_clock
        };
        assert_eq!((late("mpegts"), late("mpeg")), (Some(1.4), Some(1.4)));
        for name in ["mov,mp4,m4a,3gp,3g2,mj2", "matroska,webm", "flv", "avi", "asf", "mxf", "ogg"] {
            assert_eq!(late(name), None, "{name}");
        }
    }

    #[test]
    fn rejects_empty() {
        assert!(parse(r#"{"streams":[],"format":{}}"#).is_err());
        assert!(parse("not json").is_err());
    }
}
