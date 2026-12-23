//! Turning a failed job into a message that names the cause and the fix.
//!
//! FFmpeg's last words ("moov atom not found", "No space left on device")
//! are accurate but don't say what to do. The common failures that aren't
//! Sub20's fault get a plain sentence; anything else keeps FFmpeg's line.

use std::path::Path;

use crate::error::Error;

/// What was known about the job when it failed.
pub struct Situation<'a> {
    pub input: &'a Path,
    /// The folder the result was being written to.
    pub out_dir: &'a Path,
}

/// Whether a failed encode failed for a reason no other encoder or decoder
/// can help with: the source or the results folder gone or refused, or a full
/// disk. The files are asked about a refusal, because "Permission denied" can
/// also be the graphics card's.
pub fn not_the_encoders(error: &Error, at: &Situation) -> bool {
    let lower = error.to_string().to_lowercase();
    !at.input.exists()
        || !at.out_dir.is_dir()
        || disk_full(error, &lower)
        || (not_allowed(error, &lower)
            && (lower.contains(".part.")
                || lower.contains("opening output")
                || !can_write(at.out_dir)
                || std::fs::File::open(at.input).is_err()))
}

/// Whether a failed job can work later with the same video: what stopped it was
/// around the video, not in it. A source that is refused counts, since one that
/// another program holds open reads as refused.
///
/// shortcut: an FFmpeg that is there but doesn't answer (a launcher whose
/// program is gone, a probe that timed out) still counts against the video;
/// tell it apart when someone's clips are given up on for it.
pub fn passes(error: &Error, at: &Situation) -> bool {
    match error {
        // The system's word, on starting FFmpeg or saving: never about the video.
        Error::FfmpegMissing | Error::Io { .. } => true,
        Error::Encode(_) => not_the_encoders(error, at),
        // Said of the video, so a results folder that isn't there (yet) isn't why.
        _ => std::fs::File::open(at.input).is_err(),
    }
}

/// The message the window shows for a failed job.
pub fn explain(error: &Error, at: &Situation) -> String {
    let name = at
        .input
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| at.input.display().to_string());
    let dir = at.out_dir.display();
    let text = error.to_string();
    let lower = text.to_lowercase();

    // Checked first: a missing file explains every error that follows from it.
    if !at.input.exists() {
        return format!(
            "{name} isn't where it was any more: it was moved, renamed or deleted. Put it back and compress again."
        );
    }
    if !at.out_dir.is_dir() {
        return format!(
            "The folder for results, {dir}, is no longer there. Put it back, or choose another folder in Settings."
        );
    }
    if disk_full(error, &lower) {
        return format!(
            "The disk is full: there was no room for the result in {dir}. Free some space, or choose a folder on another disk in Settings."
        );
    }
    if not_allowed(error, &lower) {
        // Ask the files themselves first. FFmpeg's last line doesn't always
        // name the file it was refused ("Error opening output files:
        // Permission denied"), and the partial result is the only thing it
        // writes.
        let output_refused = lower.contains(".part.") || lower.contains("output") || !can_write(at.out_dir);
        let source_refused = std::fs::File::open(at.input).is_err()
            || (!output_refused && matches!(error, Error::Encode(_) | Error::Unreadable(..)));
        return if source_refused {
            format!("Sub20 isn't allowed to read {name}. Check the file's permissions, or copy it to a folder you own.")
        } else {
            format!(
                "Sub20 isn't allowed to save in {dir}. Choose another folder for results in Settings, or check that the folder isn't read-only."
            )
        };
    }
    if damaged(error, &lower) {
        return format!(
            "{name} couldn't be read as a video ({}). It may be damaged, or still being recorded or copied: if so, wait until that's done and try again.",
            detail(error)
        );
    }
    text
}

/// Whether a file can be made in `dir`, tried with a probe that is removed again.
fn can_write(dir: &Path) -> bool {
    let probe = dir.join(format!(".sub20-write-test-{}", std::process::id()));
    match std::fs::OpenOptions::new().write(true).create_new(true).open(&probe) {
        Ok(_) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(error) => error.kind() == std::io::ErrorKind::AlreadyExists,
    }
}

fn os_error(error: &Error) -> Option<i32> {
    match error {
        Error::Io { source, .. } => source.raw_os_error(),
        _ => None,
    }
}

fn disk_full(error: &Error, lower: &str) -> bool {
    // ENOSPC on Linux; ERROR_HANDLE_DISK_FULL and ERROR_DISK_FULL on Windows.
    let codes: &[i32] = if cfg!(windows) { &[39, 112] } else { &[28] };
    os_error(error).is_some_and(|code| codes.contains(&code))
        || lower.contains("no space left on device")
        || lower.contains("not enough space on the disk")
        || lower.contains("disk quota exceeded")
}

fn not_allowed(error: &Error, lower: &str) -> bool {
    // EROFS on Linux.
    let read_only = !cfg!(windows) && os_error(error) == Some(30);
    matches!(error, Error::Io { source, .. } if source.kind() == std::io::ErrorKind::PermissionDenied)
        || read_only
        || ["permission denied", "access is denied", "read-only file system", "operation not permitted"]
            .iter()
            .any(|words| lower.contains(words))
}

fn damaged(error: &Error, lower: &str) -> bool {
    matches!(error, Error::Unreadable(..))
        || [
            "invalid data found",
            "moov atom not found",
            "corrupt",
            "truncat",
            "partial file",
            "end of file",
            "error while decoding",
            "invalid nal",
            "ebml header parsing failed",
        ]
        .iter()
        .any(|words| lower.contains(words))
}

/// FFmpeg's own words, without the path in front of them.
fn detail(error: &Error) -> String {
    let raw = match error {
        Error::Unreadable(_, detail) | Error::Encode(detail) => detail.clone(),
        other => other.to_string(),
    };
    // "C:\clips\a.mp4: Invalid data found…" → "Invalid data found…"
    match raw.rsplit_once(": ") {
        Some((_, words)) if !words.is_empty() => words.trim().to_string(),
        _ => raw.trim().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    struct Bench {
        _dir: tempfile::TempDir,
        input: PathBuf,
        out: PathBuf,
    }

    fn bench() -> Bench {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("clip.mp4");
        std::fs::write(&input, b"x").unwrap();
        let out = dir.path().join("out");
        std::fs::create_dir(&out).unwrap();
        Bench { input, out, _dir: dir }
    }

    fn say(error: Error, b: &Bench) -> String {
        explain(&error, &Situation { input: &b.input, out_dir: &b.out })
    }

    #[test]
    fn a_source_that_vanished_is_named() {
        let b = bench();
        std::fs::remove_file(&b.input).unwrap();
        let message = say(Error::Encode("clip.mp4: No such file or directory".into()), &b);
        assert!(message.starts_with("clip.mp4 isn't where it was any more"), "{message}");
    }

    #[test]
    fn a_results_folder_that_vanished_is_named() {
        let b = bench();
        std::fs::remove_dir(&b.out).unwrap();
        let message = say(Error::Encode("Error opening output files: No such file or directory".into()), &b);
        assert!(message.starts_with("The folder for results"), "{message}");
        assert!(message.contains("choose another folder in Settings"), "{message}");
    }

    #[test]
    fn a_full_disk_is_named_from_ffmpeg_and_from_the_system() {
        let b = bench();
        let from_ffmpeg = say(Error::Encode("Error writing trailer: No space left on device".into()), &b);
        assert!(from_ffmpeg.starts_with("The disk is full"), "{from_ffmpeg}");

        let code = if cfg!(windows) { 112 } else { 28 };
        let from_system = say(Error::io("could not move the result", std::io::Error::from_raw_os_error(code)), &b);
        assert!(from_system.starts_with("The disk is full"), "{from_system}");
    }

    #[test]
    fn a_folder_that_refuses_writing_is_told_apart_from_a_source_that_refuses_reading() {
        let b = bench();
        let write = say(Error::Encode("/out/.clip.1234abcd.part.mp4: Permission denied".into()), &b);
        assert!(write.starts_with("Sub20 isn't allowed to save in"), "{write}");

        let create =
            say(Error::io("could not create /out", std::io::Error::from(std::io::ErrorKind::PermissionDenied)), &b);
        assert!(create.starts_with("Sub20 isn't allowed to save in"), "{create}");

        let read = say(Error::Encode("clip.mp4: Permission denied".into()), &b);
        assert!(read.starts_with("Sub20 isn't allowed to read clip.mp4"), "{read}");

        // FFmpeg's last line often doesn't name the file it was refused.
        let unnamed = say(Error::Encode("Error opening output files: Permission denied".into()), &b);
        assert!(unnamed.starts_with("Sub20 isn't allowed to save in"), "{unnamed}");
    }

    #[cfg(unix)]
    #[test]
    fn a_read_only_folder_is_blamed_even_when_ffmpeg_names_no_file() {
        use std::os::unix::fs::PermissionsExt;
        let b = bench();
        std::fs::set_permissions(&b.out, std::fs::Permissions::from_mode(0o555)).unwrap();
        if can_write(&b.out) {
            return; // root writes anywhere
        }
        let message = say(Error::Encode("Permission denied".into()), &b);
        std::fs::set_permissions(&b.out, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(message.starts_with("Sub20 isn't allowed to save in"), "{message}");
    }

    #[test]
    fn only_a_failure_that_would_repeat_stops_the_fallback() {
        let b = bench();
        let theirs = |words: &str| {
            !not_the_encoders(&Error::Encode(words.into()), &Situation { input: &b.input, out_dir: &b.out })
        };
        assert!(!theirs("Error writing trailer: No space left on device"));
        assert!(!theirs("Error opening output files: Permission denied"));
        assert!(!theirs("/out/.clip.1234abcd.part.mp4: Permission denied"));

        assert!(theirs("[h264_nvenc @ 0x1] Cannot load libcuda.so.1"));
        assert!(theirs("[h264_nvenc @ 0x1] OpenEncodeSessionEx failed: out of memory (10)"));
        // The graphics card's own refusal (VAAPI without the render group).
        assert!(theirs("Failed to set value '/dev/dri/renderD128' for option 'vaapi_device': Permission denied"));
        // A hardware decoder can trip over what the CPU's reads.
        assert!(theirs("Error while decoding stream #0:0: Invalid data found when processing input"));

        std::fs::remove_file(&b.input).unwrap();
        assert!(!theirs("anything at all"));
    }

    #[test]
    fn a_failure_passes_when_the_video_is_not_to_blame() {
        let b = bench();
        let passing = |error: Error| passes(&error, &Situation { input: &b.input, out_dir: &b.out });
        assert!(passing(Error::Encode("Error writing trailer: No space left on device".into())));
        assert!(passing(Error::Encode("/out/.clip.1234abcd.part.mp4: Permission denied".into())));
        assert!(passing(Error::io("could not save", std::io::Error::from(std::io::ErrorKind::PermissionDenied))));
        assert!(passing(Error::FfmpegMissing));
        assert!(passing(Error::io("could not start FFmpeg", std::io::Error::from(std::io::ErrorKind::NotFound))));

        assert!(!passing(Error::Unreadable(b.input.clone(), "clip.mp4: moov atom not found".into())));
        // FFmpeg's word for any unnamed failure, a damaged file's too.
        assert!(!passing(Error::Encode("Error while decoding: Operation not permitted".into())));
        assert!(!passing(Error::OverLimit("too big".into())));

        std::fs::remove_dir(&b.out).unwrap();
        assert!(passing(Error::Encode("anything at all".into())), "the results folder is gone");
        assert!(!passing(Error::Unreadable(b.input.clone(), "clip.mp4: moov atom not found".into())), "not the folder");
        std::fs::create_dir(&b.out).unwrap();
        // With the results beside it, a clip goes with its drive and comes back with it.
        std::fs::remove_file(&b.input).unwrap();
        assert!(passing(Error::Encode("anything at all".into())), "the source is gone");
    }

    #[test]
    fn a_damaged_source_says_so_and_keeps_ffmpegs_words() {
        let b = bench();
        let message = say(Error::Unreadable(b.input.clone(), "C:\\clips\\clip.mp4: moov atom not found".into()), &b);
        assert!(message.starts_with("clip.mp4 couldn't be read as a video"), "{message}");
        assert!(message.contains("(moov atom not found)"), "{message}");
        assert!(message.contains("still being recorded or copied"), "{message}");
    }

    #[test]
    fn anything_else_keeps_the_original_message() {
        let b = bench();
        let message = say(Error::Encode("[h264_nvenc @ 0x1] Cannot load libcuda.so.1".into()), &b);
        assert_eq!(message, "FFmpeg stopped with an error: [h264_nvenc @ 0x1] Cannot load libcuda.so.1");
    }
}
