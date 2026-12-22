//! Reading a file's facts with FFprobe.

#[cfg(feature = "engine")]
use std::{path::Path, time::Duration};

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(feature = "engine")]
use crate::error::{Error, Result};
#[cfg(feature = "engine")]
use crate::ffmpeg::{self, Tools};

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

/// Runs FFprobe on `path`.
#[cfg(feature = "engine")]
pub async fn probe(tools: &Tools, path: &Path) -> Result<MediaInfo> {
    let mut cmd = tools.ffprobe();
    cmd.args(crate::command::LOCAL_ONLY)
        .args(["-v", "error", "-print_format", "json", "-show_format", "-show_streams"])
        .arg(path);
    let out = ffmpeg::run(&mut cmd, Duration::from_secs(30)).await?;
    if !out.ok {
        return Err(Error::Unreadable(path.to_path_buf(), ffmpeg::tail(&out.stderr, 2)));
    }
    let root = json(&out.stdout).map_err(|e| Error::Unreadable(path.to_path_buf(), e))?;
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

    let is_cover = |s: &Value| s.pointer("/disposition/attached_pic").and_then(Value::as_i64) == Some(1);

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
    fn rejects_empty() {
        assert!(parse(r#"{"streams":[],"format":{}}"#).is_err());
        assert!(parse("not json").is_err());
    }
}
