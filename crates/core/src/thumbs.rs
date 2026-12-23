//! Still frames for the trim timeline and the preview.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::command::{self, Lead, LOCAL_ONLY};
use crate::error::{Error, IoContext, Result};
use crate::ffmpeg::{self, Tools};
use crate::probe;

/// Frames extracted at once. Each is a short-lived FFmpeg process.
const PARALLEL: usize = 4;

/// `probe::lead` for a picture at `at`: without it an MPEG stream gives the
/// next keyframe's, or none after the last.
// shortcut: told by the name, since asking FFprobe adds over 0.1 s to each picture; pass on `MediaInfo::mpeg_clock` if streams under another name turn up.
async fn lead(tools: &Tools, input: &Path, at: f64) -> Option<Lead> {
    let extension = input.extension().and_then(|e| e.to_str()).unwrap_or_default().to_ascii_lowercase();
    match extension.as_str() {
        "ts" | "m2ts" | "mts" | "mpg" | "mpeg" | "vob" => probe::lead(tools, input, at).await,
        _ => None,
    }
}

fn cache_key(input: &Path, count: usize, height: u32) -> String {
    let mut hasher = DefaultHasher::new();
    input.hash(&mut hasher);
    count.hash(&mut hasher);
    height.hash(&mut hasher);
    if let Ok(meta) = std::fs::metadata(input) {
        meta.len().hash(&mut hasher);
        if let Ok(modified) = meta.modified() {
            modified.hash(&mut hasher);
        }
    }
    format!("{:016x}", hasher.finish())
}

/// Cuts `count` evenly spaced thumbnails, `height` pixels tall, and returns
/// their paths in order. Results are cached under `cache_dir`, keyed by the
/// file's path, size and modification time.
///
/// `on_frame` hears about each thumbnail as soon as it exists (cached ones
/// first), with its place in the strip, so the timeline can fill in as it
/// goes. Frames are cut roughly left to right.
pub async fn filmstrip(
    tools: &Tools,
    input: &Path,
    duration: f64,
    count: usize,
    height: u32,
    cache_dir: &Path,
    mut on_frame: impl FnMut(usize, &Path),
) -> Result<Vec<PathBuf>> {
    let count = count.clamp(1, 60);
    let dir = cache_dir.join(cache_key(input, count, height));
    std::fs::create_dir_all(&dir).ctx("could not create the thumbnail cache")?;
    let paths: Vec<PathBuf> = (0..count).map(|i| dir.join(format!("{i:03}.jpg"))).collect();

    let limit = Arc::new(Semaphore::new(PARALLEL));
    let mut tasks = JoinSet::new();
    for (i, path) in paths.iter().enumerate() {
        if path.is_file() {
            on_frame(i, path);
            continue;
        }
        // Sample the middle of each slice; stay clear of the very end, where
        // seeking can land past the last frame.
        let at = ((i as f64 + 0.5) / count as f64 * duration).min((duration - 0.1).max(0.0));
        let (tools, input, path, limit) = (tools.clone(), input.to_path_buf(), path.clone(), limit.clone());
        tasks.spawn(async move {
            let _slot = limit.acquire().await;
            let [before, after] = command::seek(at, lead(&tools, &input, at).await);
            let mut cmd = tools.ffmpeg();
            // Thumbnails need not be frame-exact: take the keyframe at the
            // seek point instead of decoding forward to the exact time.
            cmd.args(["-y", "-loglevel", "error", "-noaccurate_seek"])
                .args(before)
                .args(LOCAL_ONLY)
                .arg("-i")
                .arg(&input)
                .args(after)
                .args(["-frames:v", "1", "-an", "-sn", "-dn"])
                .args(["-vf", &format!("scale=-2:{height}:flags=fast_bilinear")])
                .args(["-q:v", "6"])
                .arg(&path);
            let _ = ffmpeg::run(&mut cmd, Duration::from_secs(30)).await;
            i
        });
    }
    while let Some(done) = tasks.join_next().await {
        if let Ok(i) = done {
            if paths[i].is_file() {
                on_frame(i, &paths[i]);
            }
        }
    }

    // A frame can be missing (broken spot in the file). Borrow a neighbor so
    // the strip has no holes.
    let made: Vec<bool> = paths.iter().map(|p| p.is_file()).collect();
    if !made.iter().any(|m| *m) {
        return Err(Error::Encode("no preview frames could be read from this video".into()));
    }
    let filled = (0..count)
        .map(|i| {
            let nearest = (0..count).filter(|j| made[*j]).min_by_key(|j| j.abs_diff(i)).expect("at least one frame");
            paths[nearest].clone()
        })
        .collect();
    Ok(filled)
}

/// One JPEG frame at `at` seconds, at most `max_height` pixels tall. Used
/// when the window cannot play the source format itself.
pub async fn frame(tools: &Tools, input: &Path, at: f64, max_height: u32) -> Result<Vec<u8>> {
    let at = at.max(0.0);
    let [before, after] = command::seek(at, lead(tools, input, at).await);
    let mut cmd = tools.ffmpeg();
    cmd.args(["-loglevel", "error"])
        .args(before)
        .args(LOCAL_ONLY)
        .arg("-i")
        .arg(input)
        .args(after)
        .args(["-frames:v", "1", "-an", "-sn", "-dn"])
        .args(["-vf", &format!("scale=-2:'min(ih,{max_height})':flags=bilinear")])
        .args(["-c:v", "mjpeg", "-q:v", "4", "-f", "image2pipe", "pipe:1"]);
    let (ok, bytes, stderr) = ffmpeg::run_bytes(&mut cmd, Duration::from_secs(30)).await?;
    if ok && !bytes.is_empty() {
        Ok(bytes)
    } else {
        Err(Error::Encode(ffmpeg::tail(&stderr, 1)))
    }
}

/// Deletes cached thumbnail sets not touched for `max_age`.
pub fn prune_cache(cache_dir: &Path, max_age: Duration) {
    let Ok(entries) = std::fs::read_dir(cache_dir) else { return };
    let now = SystemTime::now();
    for entry in entries.flatten() {
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|modified| now.duration_since(modified).ok())
            .is_some_and(|age| age > max_age);
        if old && entry.path().is_dir() {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FFmpeg that can't start, so every frame not already cached is missing.
    fn no_ffmpeg(dir: &Path) -> Tools {
        Tools { ffmpeg: dir.join("missing-ffmpeg"), ffprobe: dir.join("missing-ffprobe") }
    }

    #[tokio::test]
    async fn cached_frames_are_reported_and_fill_the_holes() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("clip.mp4");
        std::fs::write(&input, b"a video").unwrap();
        let cache = dir.path().join("thumbs");
        let set = cache.join(cache_key(&input, 5, 90));
        std::fs::create_dir_all(&set).unwrap();
        for i in [0, 3] {
            std::fs::write(set.join(format!("{i:03}.jpg")), b"jpeg").unwrap();
        }
        let mut heard = Vec::new();
        let strip = filmstrip(&no_ffmpeg(dir.path()), &input, 10.0, 5, 90, &cache, |i, _| heard.push(i)).await.unwrap();
        assert_eq!(heard, [0, 3], "only frames that exist are reported");
        // Each hole borrows its nearest frame, so the strip has none.
        let names: Vec<_> = strip.iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
        assert_eq!(names, ["000.jpg", "000.jpg", "003.jpg", "003.jpg", "003.jpg"]);
    }

    #[tokio::test]
    async fn no_frames_at_all_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("clip.mp4");
        std::fs::write(&input, b"a video").unwrap();
        let made = filmstrip(&no_ffmpeg(dir.path()), &input, 10.0, 3, 90, &dir.path().join("thumbs"), |_, _| {}).await;
        assert!(matches!(made, Err(Error::Encode(_))));
    }

    #[test]
    fn the_cache_key_changes_with_the_file_and_the_strip() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("clip.mp4");
        std::fs::write(&input, b"a video").unwrap();
        let key = cache_key(&input, 20, 90);
        assert_eq!(key, cache_key(&input, 20, 90));
        assert_ne!(key, cache_key(&input, 21, 90));
        assert_ne!(key, cache_key(&input, 20, 120));
        // Re-recorded under the same name: a new size means new frames.
        std::fs::write(&input, b"a longer video").unwrap();
        assert_ne!(key, cache_key(&input, 20, 90));
    }

    #[test]
    fn pruning_drops_old_sets_and_leaves_other_files() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("set")).unwrap();
        std::fs::write(dir.path().join("note.txt"), b"not a set").unwrap();
        prune_cache(dir.path(), Duration::from_secs(3600));
        assert!(dir.path().join("set").exists(), "a fresh set stays");
        std::thread::sleep(Duration::from_millis(20));
        prune_cache(dir.path(), Duration::ZERO);
        assert!(!dir.path().join("set").exists());
        assert!(dir.path().join("note.txt").exists());
        prune_cache(&dir.path().join("absent"), Duration::ZERO);
    }
}
