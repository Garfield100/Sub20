//! End-to-end tests that run real FFmpeg encodes.
//!
//! They need `ffmpeg` and `ffprobe` on PATH and are skipped (with a note)
//! when those are missing.

use std::ops::{Range, RangeBounds};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use sub20_core::encoders::{self, Codec};
use sub20_core::engine::Failure;
use sub20_core::ffmpeg::{self, Tools};
use sub20_core::job::{AudioChoice, Container, Effort, EncodeOptions, JobEvent, JobSpec, Origin, Stopped, Track, Trim};
use sub20_core::settings::{Existing, Originals};
use sub20_core::watch::{Arrival, WatchStatus, Watcher, PILE};
use sub20_core::{plan, probe, thumbs, Engine};

const MB: u64 = 1024 * 1024;

#[derive(Default)]
struct Events(Mutex<Vec<JobEvent>>);

impl Events {
    fn all(&self) -> Vec<JobEvent> {
        self.0.lock().unwrap().clone()
    }
}

struct Bench {
    _dir: tempfile::TempDir,
    root: PathBuf,
    engine: Engine,
    events: Arc<Events>,
    tools: Tools,
}

/// Says why a test can't run here. With `SUB20_E2E_STRICT` set (the FFmpeg
/// build workflow sets it, to test its own FFmpeg), that is a failure.
fn skip(why: &str) {
    if std::env::var_os("SUB20_E2E_STRICT").is_some() {
        panic!("can't skip under SUB20_E2E_STRICT: {why}");
    }
    eprintln!("skipped: {why}");
}

fn tools() -> Option<Tools> {
    match Tools::locate(None, &[]) {
        Ok(tools) => Some(tools),
        Err(_) => {
            skip("FFmpeg is not installed");
            None
        }
    }
}

/// A busy 720p test pattern with a tone, `seconds` long.
async fn make_source(tools: &Tools, path: &Path, seconds: u32, size: &str) {
    let mut cmd = tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-f", "lavfi", "-i"])
        .arg(format!("testsrc2=s={size}:r=30:d={seconds}"))
        .args(["-f", "lavfi", "-i"])
        .arg(format!("sine=frequency=440:duration={seconds}"))
        .args(["-c:v", "libx264", "-preset", "ultrafast", "-crf", "18", "-pix_fmt", "yuv420p"])
        .args(["-c:a", "aac", "-b:a", "128k", "-shortest"])
        .arg(path);
    let out = ffmpeg::run(&mut cmd, Duration::from_secs(300)).await.unwrap();
    assert!(out.ok, "could not make the test video: {}", out.stderr);
}

/// An engine whose bin is a folder of the test's own, never the system's.
fn engine_at(root: &Path, sink: impl Fn(JobEvent) + Send + Sync + 'static) -> Engine {
    let bin = root.join("bin");
    let to_bin = move |file: &Path| {
        std::fs::create_dir_all(&bin)?;
        std::fs::rename(file, bin.join(file.file_name().unwrap()))
    };
    Engine::with_bin(&root.join("data"), &root.join("work"), Vec::new(), Arc::new(sink), Box::new(to_bin))
}

async fn bench() -> Option<Bench> {
    let tools = tools()?;
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_path_buf();
    let events = Arc::new(Events::default());
    let sink = events.clone();
    let engine = engine_at(&root, move |event| sink.0.lock().unwrap().push(event));
    Some(Bench { _dir: dir, root, engine, events, tools })
}

fn spec(input: &Path, options: EncodeOptions) -> JobSpec {
    JobSpec {
        input: input.to_path_buf(),
        trim: None,
        options,
        output_dir: None,
        origin: Origin::Manual,
        output_name: None,
        replace_original: false,
    }
}

fn no_leftovers(dir: &Path) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        assert!(!name.contains(".part."), "partial file left behind: {name}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn fits_the_target_and_reports_progress() {
    let Some(b) = bench().await else { return };
    let input = b.root.join("pattern.mp4");
    make_source(&b.tools, &input, 20, "1280x720").await;

    // libx264 by name: on a machine with a GPU the automatic choice would be
    // a hardware encoder (see `a_hardware_encoder_that_misses_hands_over_to_the_cpu`).
    let options = EncodeOptions { target_mb: 1.0, encoder: Some("libx264".into()), ..EncodeOptions::default() };
    let (_, done) = b.engine.submit_and_wait(spec(&input, options));
    let result = done.await.unwrap().expect("the job should succeed");

    assert!(result.size_bytes <= MB, "{} bytes is over 1 MB", result.size_bytes);
    assert!(result.size_bytes > MB * 6 / 10, "{} bytes wastes the budget", result.size_bytes);
    assert_eq!(result.output.file_name().unwrap(), "pattern-1mb.mp4");
    assert_eq!(result.encoder, "libx264");

    let info = probe::probe(&b.tools, &result.output).await.unwrap();
    assert!((info.duration - 20.0).abs() < 0.3, "duration {}", info.duration);
    assert_eq!(info.video_codec.as_deref(), Some("h264"));
    assert_eq!(info.audio_codec.as_deref(), Some("aac"));
    assert_eq!((info.width, info.height), (result.width, result.height));

    let events = b.events.all();
    assert!(matches!(events.first(), Some(JobEvent::Queued { .. })));
    assert!(matches!(events.last(), Some(JobEvent::Done { .. })));
    let percents: Vec<f64> = events
        .iter()
        .filter_map(|e| match e {
            JobEvent::Progress { percent, .. } => Some(*percent),
            _ => None,
        })
        .collect();
    assert!(percents.len() >= 3, "expected several progress updates, got {percents:?}");
    assert!(events.iter().any(|e| matches!(e, JobEvent::Started { encoder, .. } if encoder == "libx264")));
    assert_eq!(b.engine.history().list().len(), 1);
    no_leftovers(&b.root);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_clip_that_already_fits_is_not_blown_up_to_the_limit() {
    let Some(b) = bench().await else { return };
    let input = b.root.join("small.mp4");
    // Noise takes any bitrate it is given, so without the cap the result fills the limit.
    let mut cmd = b.tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc2=s=1280x720:r=30:d=6,noise=alls=20:allf=t"])
        .args(["-c:v", "libx264", "-preset", "veryfast", "-b:v", "1500k", "-maxrate", "1500k", "-bufsize", "1500k"])
        .args(["-pix_fmt", "yuv420p"])
        .arg(&input);
    let made = ffmpeg::run(&mut cmd, Duration::from_secs(300)).await.unwrap();
    assert!(made.ok, "could not make the test video: {}", made.stderr);
    let source = probe::probe(&b.tools, &input).await.unwrap();
    let limit = source.size_bytes * 8;
    let options = |encoder: &str| EncodeOptions {
        target_mb: limit as f64 / MB as f64,
        encoder: Some(encoder.into()),
        ..EncodeOptions::default()
    };

    // The window's plan names the capped bitrate as soon as it is known which encoders work.
    let planned = plan::plan(&source, None, &options("libx264")).unwrap();
    assert_eq!(b.engine.estimate(&source, None, &options("libx264")).unwrap(), planned);
    b.engine.hardware(false).await.unwrap();
    let shown = b.engine.estimate(&source, None, &options("libx264")).unwrap();
    assert!(shown.video_kbps < planned.video_kbps, "{} of {}", shown.video_kbps, planned.video_kbps);

    let (_, done) = b.engine.submit_and_wait(spec(&input, options("libx264")));
    let result = done.await.unwrap().expect("the job should succeed");
    // The headroom is on the video; the encoder's drift gets a tenth.
    let most = source.size_bytes as f64 * 2.5 * 1.1;
    assert!((result.size_bytes as f64) < most, "{} bytes from {}", result.size_bytes, source.size_bytes);
    assert_eq!(result.video_kbps, shown.video_kbps, "the bitrate shown is the bitrate used");
    let started = b.events.all().into_iter().find_map(|e| match e {
        JobEvent::Started { video_kbps, .. } => Some(video_kbps),
        _ => None,
    });
    assert_eq!(started, Some(shown.video_kbps));

    // A typed bitrate stays as typed.
    let typed = EncodeOptions { video_kbps: Some(f64::from(result.video_kbps) * 2.0), ..options("libx264") };
    let (_, done) = b.engine.submit_and_wait(spec(&input, typed));
    assert_eq!(done.await.unwrap().expect("the job should succeed").video_kbps, result.video_kbps * 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn trim_keeps_only_the_chosen_part() {
    let Some(b) = bench().await else { return };
    let input = b.root.join("long.mp4");
    make_source(&b.tools, &input, 20, "1280x720").await;

    let mut job = spec(&input, EncodeOptions { target_mb: 0.5, ..EncodeOptions::default() });
    job.trim = Some(Trim { start: 5.0, end: 11.0 });
    job.output_dir = Some(b.root.join("out"));
    let (_, done) = b.engine.submit_and_wait(job);
    let result = done.await.unwrap().expect("the job should succeed");

    assert!(result.output.starts_with(b.root.join("out")));
    assert!(result.size_bytes <= MB / 2, "{} bytes is over 0.5 MB", result.size_bytes);
    let info = probe::probe(&b.tools, &result.output).await.unwrap();
    assert!((info.duration - 6.0).abs() < 0.2, "kept {} s, wanted 6", info.duration);
    assert_eq!(result.duration, 6.0);
    assert!(b.engine.history().list()[0].trimmed);
}

#[tokio::test(flavor = "multi_thread")]
async fn hevc_av1_and_two_pass_all_land_under_the_limit() {
    let Some(b) = bench().await else { return };
    let input = b.root.join("clip.mp4");
    make_source(&b.tools, &input, 8, "854x480").await;
    let report = b.engine.hardware(false).await.unwrap();

    let cases = [
        ("libx265", EncodeOptions { codec: Codec::Hevc, target_mb: 0.5, ..Default::default() }, "hevc", "aac"),
        (
            "libsvtav1",
            EncodeOptions {
                codec: Codec::Av1,
                target_mb: 0.5,
                container: Container::Mkv,
                effort: Effort::P2,
                audio: AudioChoice::Opus,
                ..Default::default()
            },
            "av1",
            "opus",
        ),
        ("libx264", EncodeOptions { effort: Effort::Max, target_mb: 0.4, ..Default::default() }, "h264", "aac"),
        (
            "libx265",
            EncodeOptions { codec: Codec::Hevc, effort: Effort::Max, target_mb: 0.4, ..Default::default() },
            "hevc",
            "aac",
        ),
    ];
    for (encoder, options, video, audio) in cases {
        if !report.works(encoder) {
            skip(&format!("{encoder} is not in this FFmpeg build"));
            continue;
        }
        let target = (options.target_mb * MB as f64) as u64;
        let two_pass = options.effort == Effort::Max;
        let options = EncodeOptions { encoder: Some(encoder.into()), ..options };
        let (id, done) = b.engine.submit_and_wait(spec(&input, options));
        let result = done.await.unwrap().unwrap_or_else(|e| panic!("{encoder} failed: {e}"));
        assert_eq!(result.encoder, encoder);
        assert!(result.size_bytes <= target, "{encoder}: {} bytes over {target}", result.size_bytes);
        let info = probe::probe(&b.tools, &result.output).await.unwrap();
        assert_eq!(info.video_codec.as_deref(), Some(video), "{encoder}");
        assert_eq!(info.audio_codec.as_deref(), Some(audio), "{encoder}");
        assert!((info.duration - 8.0).abs() < 0.3, "{encoder}: duration {}", info.duration);
        if two_pass {
            let phases: Vec<_> = b
                .events
                .all()
                .into_iter()
                .filter(|e| e.id() == id)
                .filter_map(|e| match e {
                    JobEvent::Progress { phase, .. } => Some(phase),
                    _ => None,
                })
                .collect();
            assert!(phases.contains(&sub20_core::job::Phase::Analysis), "{encoder}: no first pass seen");
        }
    }
    // Scratch folders for pass logs are cleaned up.
    let leftovers = std::fs::read_dir(b.root.join("work")).map(|d| d.count()).unwrap_or(0);
    assert_eq!(leftovers, 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_broken_hardware_encoder_falls_back_to_the_cpu() {
    let Some(b) = bench().await else { return };
    let report = b.engine.hardware(false).await.unwrap();
    if report.works("h264_nvenc") {
        eprintln!("skipped: this machine has a working NVENC");
        return;
    }
    let input = b.root.join("clip.mp4");
    make_source(&b.tools, &input, 4, "640x360").await;
    let options = EncodeOptions { encoder: Some("h264_nvenc".into()), target_mb: 0.3, ..Default::default() };
    let (_, done) = b.engine.submit_and_wait(spec(&input, options));
    let result = done.await.unwrap().expect("the job should finish on the CPU");
    assert_eq!(result.encoder, "libx264");
    assert!(!result.hardware);
    assert_eq!(result.fell_back_from.as_deref(), Some("h264_nvenc"));
    assert!(b.events.all().iter().any(|e| matches!(e, JobEvent::Fallback { to, .. } if to == "libx264")));
}

/// A tight limit on a busy clip: h264_nvenc cannot go below about 600 kbps at
/// 720p30 and lands ~80% over. The job must hand over to the CPU and still
/// fit, never save an over-limit file. Other GPUs may hit the target
/// themselves; either way the result fits.
#[tokio::test(flavor = "multi_thread")]
async fn a_hardware_encoder_that_misses_hands_over_to_the_cpu() {
    let Some(b) = bench().await else { return };
    let report = b.engine.hardware(false).await.unwrap();
    let Some(hardware) = report.best(Codec::H264, &Default::default()).filter(|e| e.family.is_hardware()) else {
        eprintln!("skipped: no working H.264 hardware encoder");
        return;
    };
    let input = b.root.join("pattern.mp4");
    make_source(&b.tools, &input, 20, "1280x720").await;

    let options = EncodeOptions { target_mb: 1.0, ..EncodeOptions::default() };
    let (_, done) = b.engine.submit_and_wait(spec(&input, options));
    let result = done.await.unwrap().expect("the job should succeed");

    assert!(result.size_bytes <= MB, "{}: {} bytes is over 1 MB", result.encoder, result.size_bytes);
    let events = b.events.all();
    assert!(events.iter().any(|e| matches!(e, JobEvent::Started { encoder, .. } if encoder == hardware.name)));
    if result.encoder != hardware.name {
        assert_eq!(result.encoder, "libx264");
        assert_eq!(result.fell_back_from.as_deref(), Some(hardware.name));
        assert!(events.iter().any(|e| matches!(e, JobEvent::Fallback { from, to, .. }
            if from == hardware.name && to == "libx264")));
    }
    no_leftovers(&b.root);
}

/// A hardware encoder that can't get under the limit tries one picture size
/// smaller on the same encoder before the CPU, and the result reports the
/// picture it has. A 1080p60 noise clip at the bitrate where `h264_nvenc`
/// floored on a clip like it (`record.md`, P2-T2); which way it ends depends
/// on the GPU, so each ending is checked for what it must hold.
#[tokio::test(flavor = "multi_thread")]
async fn a_hardware_encoder_at_its_floor_tries_a_smaller_picture_first() {
    let Some(b) = bench().await else { return };
    let report = b.engine.hardware(false).await.unwrap();
    let Some(hardware) = report.best(Codec::H264, &Default::default()).filter(|e| e.family.is_hardware()) else {
        eprintln!("skipped: no working H.264 hardware encoder");
        return;
    };
    let input = b.root.join("noise.mp4");
    let mut cmd = b.tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-f", "lavfi", "-i"])
        .arg("testsrc2=s=1920x1080:r=60:d=20,noise=alls=12:allf=t+u")
        .args(["-f", "lavfi", "-i", "sine=frequency=440:duration=20"])
        .args(["-c:v", "libx264", "-preset", "veryfast", "-crf", "18", "-pix_fmt", "yuv420p", "-g", "120"])
        .args(["-c:a", "aac", "-b:a", "160k", "-shortest"])
        .arg(&input);
    let out = ffmpeg::run(&mut cmd, Duration::from_secs(300)).await.unwrap();
    assert!(out.ok, "could not make the test video: {}", out.stderr);

    // 20 MB a minute, about 2600 kbps of 1080p60: where the clip still steps down with the aim
    // for short ones (at 6.7 MB it lands at 1080p).
    let options = EncodeOptions { target_mb: 6.82, ..EncodeOptions::default() };
    let (_, done) = b.engine.submit_and_wait(spec(&input, options));
    let result = done.await.unwrap().expect("the job should succeed");
    let events = b.events.all();
    let started = events.iter().find_map(|e| match e {
        JobEvent::Started { encoder, width, height, .. } => Some((encoder.clone(), *width, *height)),
        _ => None,
    });
    assert_eq!(started, Some((hardware.name.to_string(), 1920, 1080)), "planned at 1080p on the GPU");
    assert!(result.size_bytes as f64 <= 6.82 * MB as f64, "{} bytes is over the limit", result.size_bytes);
    let ending = if result.encoder == hardware.name && (result.width, result.height) == (1920, 1080) {
        "landed at 1080p on the GPU"
    } else if result.encoder == hardware.name {
        // Stepped down one rung, on the same encoder.
        assert_eq!((result.width, result.height), (1280, 720));
        "stepped down to 720p on the GPU"
    } else {
        // The CPU encodes the planned picture.
        assert_eq!((result.encoder.as_str(), result.width, result.height), ("libx264", 1920, 1080));
        assert_eq!(result.fell_back_from.as_deref(), Some(hardware.name));
        "went to the CPU at 1080p"
    };
    eprintln!("{}: {ending} in {} tries", hardware.name, result.attempts);
    no_leftovers(&b.root);
}

#[tokio::test(flavor = "multi_thread")]
async fn cancel_stops_the_encode_and_cleans_up() {
    let Some(b) = bench().await else { return };
    let input = b.root.join("slow.mp4");
    make_source(&b.tools, &input, 30, "1920x1080").await;
    // One job at a time, so the second waits in the queue whatever the core count.
    b.engine.settings().update(|s| s.parallel_jobs = 1).unwrap();
    // Slow on purpose, so there is time to cancel.
    let options = EncodeOptions { target_mb: 20.0, effort: Effort::P7, auto_resolution: false, ..Default::default() };
    let (first, first_done) = b.engine.submit_and_wait(spec(&input, options.clone()));
    // The second job, the watch's, waits in the queue behind the first.
    let (second, second_done) = b.engine.submit_and_wait(JobSpec { origin: Origin::Watch, ..spec(&input, options) });
    assert_eq!((b.engine.active(), b.engine.active_manual()), (2, 1), "the watch's job isn't counted as manual");

    // Wait until the first is really encoding.
    for _ in 0..200 {
        if b.events.all().iter().any(|e| matches!(e, JobEvent::Progress { percent, .. } if *percent > 0.0)) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(b.engine.cancel(&second), "a queued job can be canceled");
    assert!(b.engine.cancel(&first), "a running job can be canceled");
    assert_eq!(first_done.await.unwrap().unwrap_err().message, "canceled");
    assert_eq!(second_done.await.unwrap().unwrap_err().message, "canceled");

    let events = b.events.all();
    let canceled = events.iter().filter(|e| matches!(e, JobEvent::Canceled { .. })).count();
    assert_eq!(canceled, 2);
    assert!(!events.iter().any(|e| matches!(e, JobEvent::Started { id, .. } if *id == second)));
    assert!(!b.engine.cancel(&first), "a finished job cannot be canceled again");
    assert_eq!(b.engine.active(), 0);
    no_leftovers(&b.root);
    assert!(!b.root.join("slow-20mb.mp4").exists());
    assert!(b.engine.history().list().is_empty());
}

/// Quitting and updating stop every job through `stop_all`: once it
/// returns, no partial file is left beside the source, without waiting on
/// any job's outcome first (it waited a fixed 600 ms before, code.md 2).
#[tokio::test(flavor = "multi_thread")]
async fn stopping_everything_waits_until_no_partial_file_is_left() {
    let Some(b) = bench().await else { return };
    let input = b.root.join("slow.mp4");
    make_source(&b.tools, &input, 30, "1920x1080").await;
    b.engine.settings().update(|s| s.parallel_jobs = 1).unwrap();
    let options = EncodeOptions { target_mb: 20.0, effort: Effort::P7, auto_resolution: false, ..Default::default() };
    let _running = b.engine.submit(spec(&input, options.clone()));
    let _waiting = b.engine.submit(JobSpec { origin: Origin::Watch, ..spec(&input, options) });
    let partial_there =
        || std::fs::read_dir(&b.root).unwrap().flatten().any(|e| e.file_name().to_string_lossy().contains(".part."));
    for _ in 0..400 {
        if partial_there()
            && b.events.all().iter().any(|e| matches!(e, JobEvent::Progress { percent, .. } if *percent > 0.0))
        {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(partial_there(), "the encode never started writing");
    // Meanwhile its path is on record, for the next start if this process were killed now.
    let work = || std::fs::read_dir(b.root.join("work")).unwrap().flatten().map(|e| e.path()).collect::<Vec<_>>();
    let recorded = std::fs::read_to_string(work()[0].join("partial.txt")).unwrap();
    assert!(Path::new(&recorded).exists() && recorded.contains(".slow."), "{recorded}");

    assert!(b.engine.stop_all(sub20_core::engine::STOP_PATIENCE).await, "every job stopped in time");
    assert_eq!(b.engine.active(), 0);
    no_leftovers(&b.root);
    assert_eq!(work(), Vec::<PathBuf>::new(), "the records go with the files");
    assert!(!b.root.join("slow-20mb.mp4").exists());
}

/// Every running FFmpeg (a launcher and the FFmpeg it starts both count,
/// FFprobe doesn't), in one look: its priority, Windows's base priority (8
/// normal, 6 below normal) or Linux's nice value, and its command line.
async fn running_ffmpegs() -> Vec<(i32, String)> {
    #[cfg(windows)]
    {
        let mut cmd = tokio::process::Command::new("powershell");
        cmd.args(["-NoProfile", "-NonInteractive", "-Command"]).arg(
            "Get-CimInstance Win32_Process -Filter \"Name='ffmpeg.exe'\" | \
             ForEach-Object { \"$($_.Priority)`t$($_.CommandLine)\" }",
        );
        cmd.kill_on_drop(true);
        let Ok(out) = tokio::time::timeout(Duration::from_secs(30), cmd.output()).await else {
            eprintln!("the process query took over 30 s");
            return Vec::new();
        };
        let out = out.expect("powershell runs");
        let errors = String::from_utf8_lossy(&out.stderr);
        if !errors.trim().is_empty() {
            eprintln!("the process query said: {}", errors.trim());
        }
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter_map(|line| {
                let (priority, command) = line.split_once('\t')?;
                Some((priority.trim().parse().ok()?, command.to_string()))
            })
            .collect()
    }
    #[cfg(not(windows))]
    {
        let mut found = Vec::new();
        for entry in std::fs::read_dir("/proc").into_iter().flatten().flatten() {
            let cmdline = std::fs::read(entry.path().join("cmdline")).unwrap_or_default();
            let stat = std::fs::read_to_string(entry.path().join("stat")).unwrap_or_default();
            if let Some((name, nice)) = name_and_nice(&stat) {
                if name.starts_with("ffmpeg") {
                    found.push((nice, String::from_utf8_lossy(&cmdline).into_owned()));
                }
            }
        }
        found
    }
}

/// The FFmpegs whose command line carries `marker`, looked for until none is left or 5 s pass.
async fn left_running(marker: &str) -> Vec<String> {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let left: Vec<String> =
            running_ffmpegs().await.into_iter().map(|(_, command)| command).filter(|c| c.contains(marker)).collect();
        if left.is_empty() || Instant::now() > deadline {
            return left;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}

/// A helper run (probe, thumbnail, keyframes, encoder test) that times out
/// stops FFmpeg, also where `ffmpeg.exe` is a launcher that starts the real
/// one, as Chocolatey's shims do: killing a launcher alone leaves its child
/// running. On Windows `cmd /c` stands in for one, whatever FFmpeg is installed.
#[tokio::test(flavor = "multi_thread")]
async fn a_timed_out_helper_leaves_no_ffmpeg_behind() {
    let Some(tools) = tools() else { return };
    // 20 s of frames at their own pace: far past the limit, short enough to end by itself if left behind.
    let args = |marker: &str| {
        ["-hide_banner", "-nostdin", "-re", "-f", "lavfi", "-i", "nullsrc=s=64x64:r=10:d=20", "-metadata"]
            .map(String::from)
            .into_iter()
            .chain([format!("comment={marker}"), "-f".into(), "null".into(), "-".into()])
            .collect::<Vec<_>>()
    };
    let mut runs = vec![("plain", tools.ffmpeg().as_std().get_program().to_owned(), Vec::new())];
    if cfg!(windows) {
        let launcher = std::ffi::OsString::from("cmd");
        runs.push(("launcher", launcher, vec!["/c".into(), tools.ffmpeg.clone().into_os_string()]));
    }
    for (how, program, before) in runs {
        let marker = format!("sub20-timeout-{how}-{}", std::process::id());
        let mut cmd = tokio::process::Command::new(program);
        cmd.args(before).args(args(&marker)).stdin(std::process::Stdio::null()).kill_on_drop(true);
        let out = ffmpeg::run(&mut cmd, Duration::from_secs(2)).await;
        assert!(
            matches!(&out, Err(sub20_core::Error::Encode(e)) if e.contains("timed out")),
            "{how}: the run should time out"
        );
        let left = left_running(&marker).await;
        assert!(left.is_empty(), "{how}: FFmpeg still running after the timeout: {left:?}");
    }
}

/// Whether `id` has finished one way or another.
fn ended(event: &JobEvent, id: &str) -> bool {
    event.id() == id && matches!(event, JobEvent::Done { .. } | JobEvent::Failed { .. } | JobEvent::Canceled { .. })
}

/// The name and nice value in a Linux `/proc/…/stat` line: the name is in
/// parentheses, and nice is field 19, counted after them.
#[cfg(not(windows))]
fn name_and_nice(stat: &str) -> Option<(&str, i32)> {
    let (head, after) = stat.rsplit_once(')')?;
    let name = head.split_once('(')?.1;
    Some((name, after.split_whitespace().nth(16)?.parse().ok()?))
}

/// What a process started with no priority of its own gets: this test's own
/// priority. Windows passes a below-normal one on (GitHub's runner starts
/// tests below normal), so on Windows the test first puts itself at normal,
/// as Sub20 runs, or both encodes would read 6 and prove nothing.
async fn own_priority() -> i32 {
    #[cfg(windows)]
    {
        let mut cmd = tokio::process::Command::new("powershell");
        cmd.args(["-NoProfile", "-NonInteractive", "-Command"]).arg(format!(
            "(Get-Process -Id {pid}).PriorityClass = 'Normal'; \
             (Get-CimInstance Win32_Process -Filter \"ProcessId={pid}\").Priority",
            pid = std::process::id()
        ));
        let out = cmd.output().await.expect("powershell runs");
        String::from_utf8_lossy(&out.stdout).trim().parse().expect("a priority")
    }
    #[cfg(not(windows))]
    {
        let stat = std::fs::read_to_string("/proc/self/stat").expect("own stat");
        name_and_nice(&stat).expect("own nice").1
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_watched_clip_is_encoded_below_normal_priority() {
    let Some(b) = bench().await else { return };
    let watched = b.root.join("watched-priority.mp4");
    // Long, so that a slow look can't straddle a whole encode. A look at the processes is a PowerShell
    // query on Windows; at 30 s the manual encode ended after 24 s unseen (run 48297305086), probably
    // because a look took most of that with the other tests' encodes running (a guess: the failure
    // message now says how many looks were taken and how long the slowest was). Both are cancelled
    // once seen, so the length costs only making the source.
    make_source(&b.tools, &watched, 90, "1920x1080").await;
    let manual = b.root.join("manual-priority.mp4");
    std::fs::copy(&watched, &manual).unwrap();
    b.engine.settings().update(|s| s.parallel_jobs = 2).unwrap();
    // Slow on purpose, on the CPU, so both are still running when looked at.
    let options = EncodeOptions {
        target_mb: 20.0,
        effort: Effort::P7,
        auto_resolution: false,
        encoder: Some("libx264".into()),
        ..Default::default()
    };
    // A manual encode runs as this test does; a watched one at below normal
    // on Windows, and 10 nicer (at most 19) on Linux. Read before the
    // encodes start, since on Windows it also sets this test's priority.
    let normal = own_priority().await;
    let lowered = if cfg!(windows) { 6 } else { (normal + 10).min(19) };
    assert_ne!(normal, lowered, "this test runs at the lowest priority already, so it can't tell");

    let (watch_id, watch_done) =
        b.engine.submit_and_wait(JobSpec { origin: Origin::Watch, ..spec(&watched, options.clone()) });
    let (manual_id, manual_done) = b.engine.submit_and_wait(spec(&manual, options));

    // Look at the processes from each job's start until both have been
    // seen; they needn't be seen at the same time. Under load the watched
    // one is starved, as it should be, so the manual one may finish first.
    // One more look once both are seen, since a launcher (Chocolatey's shim)
    // can be seen before the FFmpeg it starts. A job that ends unseen fails
    // at once, saying how.
    let jobs = [(watch_id.as_str(), "watched-priority"), (manual_id.as_str(), "manual-priority")];
    let started =
        |events: &[JobEvent], id: &str| events.iter().any(|e| matches!(e, JobEvent::Started { id: i, .. } if i == id));
    let deadline = Instant::now() + Duration::from_secs(180);
    let mut seen = [Vec::new(), Vec::new()];
    let (mut looks, mut once_more, mut slowest) = (0, false, Duration::ZERO);
    let why = loop {
        if once_more {
            break String::new();
        }
        once_more = seen.iter().all(|s| !s.is_empty());
        let events = b.events.all();
        if let Some((id, marker)) = jobs
            .iter()
            .zip(&seen)
            .find_map(|(job, s)| (s.is_empty() && events.iter().any(|e| ended(e, job.0))).then_some(job))
        {
            break format!("job {id} ({marker}) ended before it was seen running, after {looks} looks at the processes, the slowest {slowest:?}");
        }
        if Instant::now() > deadline {
            break format!(
                "not both seen running in 180 s, after {looks} looks at the processes, the slowest {slowest:?}"
            );
        }
        if !once_more && !jobs.iter().zip(&seen).any(|((id, _), s)| s.is_empty() && started(&events, id)) {
            tokio::time::sleep(Duration::from_millis(50)).await;
            continue;
        }
        looks += 1;
        let look = Instant::now();
        let found = running_ffmpegs().await;
        slowest = slowest.max(look.elapsed());
        for (priority, command) in found {
            if let Some(n) = jobs.iter().position(|(_, marker)| command.contains(marker)) {
                seen[n].push(priority);
            }
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    };
    b.engine.cancel(&watch_id);
    b.engine.cancel(&manual_id);
    let _ = (watch_done.await, manual_done.await);

    if !why.is_empty() {
        let told: Vec<_> = b.events.all().into_iter().filter(|e| !matches!(e, JobEvent::Progress { .. })).collect();
        panic!("{why}; seen watched {:?}, manual {:?}; events: {told:#?}", seen[0], seen[1]);
    }
    let [watched, manual] = seen;
    assert!(watched.iter().all(|p| *p == lowered), "watched: {watched:?}, wanted {lowered}");
    assert!(manual.iter().all(|p| *p == normal), "manual: {manual:?}, wanted {normal}");
}

#[tokio::test(flavor = "multi_thread")]
async fn jobs_run_in_the_order_they_were_submitted() {
    let Some(b) = bench().await else { return };
    // One at a time: jobs pass the queue in order, but jobs running side by
    // side race to their `Started` event, so only a single slot makes that
    // event's order the queue's order.
    b.engine.settings().update(|s| s.parallel_jobs = 1).unwrap();
    let mut waiting = Vec::new();
    let mut ids = Vec::new();
    for n in 0..6 {
        let input = b.root.join(format!("clip{n}.mp4"));
        make_source(&b.tools, &input, 1, "320x240").await;
        let options = EncodeOptions { target_mb: 0.1, effort: Effort::P1, ..Default::default() };
        let (id, done) = b.engine.submit_and_wait(spec(&input, options));
        ids.push(id);
        waiting.push(done);
    }
    for done in waiting {
        done.await.unwrap().expect("each job should succeed");
    }
    let started: Vec<String> = b
        .events
        .all()
        .into_iter()
        .filter_map(|e| match e {
            JobEvent::Started { id, .. } => Some(id),
            _ => None,
        })
        .collect();
    assert_eq!(started, ids, "jobs started out of order");
}

#[tokio::test(flavor = "multi_thread")]
async fn tiny_targets_are_retried_until_they_fit() {
    let Some(b) = bench().await else { return };
    let input = b.root.join("short.mp4");
    make_source(&b.tools, &input, 2, "1280x720").await;
    // 60 KB for two busy seconds: the first try usually overshoots.
    // libx264 by name: a GPU encoder would add a hand-over to the CPU.
    let options =
        EncodeOptions { target_mb: 0.06, effort: Effort::P1, encoder: Some("libx264".into()), ..Default::default() };
    let (id, done) = b.engine.submit_and_wait(spec(&input, options));
    let outcome = done.await.unwrap();
    let retries = b.events.all().iter().filter(|e| e.id() == id && matches!(e, JobEvent::Retry { .. })).count();
    // A limit this tight is at the edge of what x264 can do, and its output
    // depends on the thread count: on a 4-core CI runner three tries can stay
    // just over. Either way the promise holds: a result that fits, or no file.
    match outcome {
        Ok(result) => {
            eprintln!(
                "size {} bytes after {} attempt(s), {retries} retry event(s)",
                result.size_bytes, result.attempts
            );
            assert_eq!(result.attempts as usize, retries + 1);
            assert!(result.size_bytes <= (0.06 * MB as f64) as u64, "{} bytes is over the limit", result.size_bytes);
        }
        Err(Failure { message, passes }) => {
            eprintln!("over the limit after {retries} retry event(s): {message}");
            assert!(message.starts_with("Could not get under the size limit"), "{message}");
            assert!(!passes, "a clip that can't fit would fail again");
            assert!(retries >= 1, "gave up without retrying");
            let saved: Vec<_> = std::fs::read_dir(&b.root)
                .unwrap()
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|name| name.starts_with("short-"))
                .collect();
            assert!(saved.is_empty(), "a result over the limit was saved: {saved:?}");
            no_leftovers(&b.root);
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn constant_quality_miss_falls_back_to_normal_size_fitting() {
    let Some(b) = bench().await else { return };
    let input = b.root.join("cq.mp4");
    make_source(&b.tools, &input, 4, "854x480").await;
    let options = EncodeOptions {
        target_mb: 0.25,
        encoder: Some("libx264".into()),
        effort: Effort::P1,
        audio: AudioChoice::None,
        auto_resolution: false,
        cq: Some(1),
        ..Default::default()
    };
    // This case exercises the target ceiling, not the lower source cap.
    let info = probe::probe(&b.tools, &input).await.unwrap();
    let planned = plan::plan(&info, None, &options).unwrap();
    let shown = planned.for_encoder(encoders::find("libx264").unwrap(), &info);
    assert_eq!(shown.video_kbps, planned.video_kbps, "the test source triggered the cap");
    assert_eq!(shown.expected_bytes, planned.target_bytes.unwrap());

    let (id, done) = b.engine.submit_and_wait(spec(&input, options));
    let result = done.await.unwrap().expect("the normal fallback should fit");
    assert!(result.size_bytes <= MB / 4, "{} bytes is over 0.25 MB", result.size_bytes);
    assert!(result.attempts >= 2, "the CQ miss was not followed by another encode");
    let events = b.events.all();
    assert!(events.iter().any(|event| matches!(
        event,
        JobEvent::Log { id: event_id, line } if event_id == &id && line.contains("Trying constant quality")
    )));
    assert!(
        events.iter().any(|event| matches!(
            event,
            JobEvent::Log { id: event_id, line }
                if event_id == &id
                    && line.contains("Constant-quality result was")
                    && line.contains("over the limit. Trying normal size fitting.")
        )),
        "the over-limit branch itself did not log: {events:#?}"
    );
    assert!(!events.iter().any(|event| matches!(
        event,
        JobEvent::Log { id: event_id, line } if event_id == &id && line.contains("Constant-quality encoding failed")
    )));
    assert!(events.iter().any(|event| matches!(event, JobEvent::Retry { id: event_id, .. } if event_id == &id)));
    no_leftovers(&b.root);
}

#[tokio::test(flavor = "multi_thread")]
async fn constant_quality_ceiling_stops_the_attempt_early() {
    let Some(b) = bench().await else { return };
    let input = b.root.join("cq-ceiling.mp4");
    make_source(&b.tools, &input, 8, "1280x720").await;
    let options = EncodeOptions {
        target_mb: 1.0,
        encoder: Some("libx264".into()),
        effort: Effort::P1,
        auto_resolution: false,
        cq: Some(1),
        ..Default::default()
    };
    let (id, done) = b.engine.submit_and_wait(spec(&input, options));
    let result = done.await.unwrap().expect("the normal fallback should fit");
    assert!(result.size_bytes <= MB, "{} bytes is over 1 MB", result.size_bytes);
    assert!(result.attempts >= 2, "the stopped CQ attempt was not followed by another encode");
    let info = probe::probe(&b.tools, &result.output).await.unwrap();
    assert!((info.duration - 8.0).abs() < 0.3, "a truncated CQ result was saved: {}", info.duration);
    let events = b.events.all();
    assert!(
        events.iter().any(|event| matches!(
            event,
            JobEvent::Log { id: event_id, line } if event_id == &id && line.contains("so FFmpeg was stopped")
        )),
        "the CQ attempt was not stopped at its ceiling: {events:#?}"
    );
    no_leftovers(&b.root);
}

#[tokio::test(flavor = "multi_thread")]
async fn constant_quality_source_cap_uses_the_lower_ceiling() {
    let Some(b) = bench().await else { return };
    let input = b.root.join("cq-source-cap.mp4");
    let mut cmd = b.tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc2=s=1280x720:r=30:d=6,noise=alls=20:allf=t"])
        .args(["-c:v", "libx264", "-preset", "veryfast", "-b:v", "1500k", "-maxrate", "1500k", "-bufsize", "1500k"])
        .args(["-pix_fmt", "yuv420p"])
        .arg(&input);
    let made = ffmpeg::run(&mut cmd, Duration::from_secs(300)).await.unwrap();
    assert!(made.ok, "could not make the test video: {}", made.stderr);

    let source = probe::probe(&b.tools, &input).await.unwrap();
    let limit = source.size_bytes * 8;
    let options = EncodeOptions {
        target_mb: limit as f64 / MB as f64,
        encoder: Some("libx264".into()),
        effort: Effort::P1,
        cq: Some(20),
        ..Default::default()
    };
    let planned = plan::plan(&source, None, &options).unwrap();
    let shown = planned.for_encoder(encoders::find("libx264").unwrap(), &source);
    assert!(shown.video_kbps < planned.video_kbps, "the test source did not trigger the cap");
    assert!(shown.expected_bytes < planned.target_bytes.unwrap(), "the cap did not lower the ceiling");

    let (id, done) = b.engine.submit_and_wait(spec(&input, options));
    let result = done.await.unwrap().expect("the normal capped fallback should fit");
    assert!(result.size_bytes <= limit, "{} bytes is over the target", result.size_bytes);
    assert!(result.attempts >= 2, "a CQ result over the source cap was kept");
    let events = b.events.all();
    assert!(
        events.iter().any(|event| matches!(
            event,
            JobEvent::Log { id: event_id, line }
                if event_id == &id && line.contains("larger than the source needs")
        )),
        "the source-cap miss did not log: {events:#?}"
    );
    assert!(!events.iter().any(|event| matches!(
        event,
        JobEvent::Log { id: event_id, line }
            if event_id == &id && line.contains("Constant-quality result was") && line.contains("over the limit")
    )));
    no_leftovers(&b.root);
}

#[tokio::test(flavor = "multi_thread")]
async fn constant_quality_fit_is_kept_without_a_retry() {
    let Some(b) = bench().await else { return };
    let input = b.root.join("cq-fit.mp4");
    make_source(&b.tools, &input, 2, "320x240").await;
    let options = EncodeOptions {
        target_mb: 1.0,
        encoder: Some("libx264".into()),
        effort: Effort::P1,
        cq: Some(51),
        ..Default::default()
    };
    let (id, done) = b.engine.submit_and_wait(spec(&input, options));
    let result = done.await.unwrap().expect("the CQ result should fit");
    assert!(result.size_bytes <= MB, "{} bytes is over 1 MB", result.size_bytes);
    assert_eq!(result.attempts, 1);
    let events = b.events.all();
    assert!(events.iter().any(|event| matches!(
        event,
        JobEvent::Log { id: event_id, line } if event_id == &id && line.contains("Trying constant quality")
    )));
    assert!(!events.iter().any(|event| matches!(event, JobEvent::Retry { id: event_id, .. } if event_id == &id)));
    no_leftovers(&b.root);
}

#[tokio::test(flavor = "multi_thread")]
async fn audio_only_and_muted() {
    let Some(b) = bench().await else { return };
    let input = b.root.join("talk.mp4");
    make_source(&b.tools, &input, 5, "640x360").await;

    let options = EncodeOptions { audio_only: true, audio: AudioChoice::Aac, audio_kbps: 96, ..Default::default() };
    let (_, done) = b.engine.submit_and_wait(spec(&input, options));
    let result = done.await.unwrap().expect("audio extraction should succeed");
    assert_eq!(result.output.file_name().unwrap(), "talk-audio.m4a");
    let info = probe::probe(&b.tools, &result.output).await.unwrap();
    assert!(!info.has_video && info.has_audio);

    let options = EncodeOptions { audio: AudioChoice::None, target_mb: 0.3, ..Default::default() };
    let (_, done) = b.engine.submit_and_wait(spec(&input, options));
    let result = done.await.unwrap().expect("muted encode should succeed");
    let info = probe::probe(&b.tools, &result.output).await.unwrap();
    assert!(info.has_video && !info.has_audio);
    assert_eq!(result.audio_kbps, 0);
}

/// The loudest sample in a file's sound, in dB (0 is full scale).
async fn max_volume(tools: &Tools, path: &Path) -> f64 {
    let mut cmd = tools.ffmpeg();
    cmd.args(["-hide_banner", "-i"]).arg(path).args(["-map", "0:a:0", "-af", "volumedetect", "-f", "null", "-"]);
    let out = ffmpeg::run(&mut cmd, Duration::from_secs(60)).await.unwrap();
    let line = out.stderr.lines().find(|l| l.contains("max_volume:")).expect("volumedetect printed nothing");
    line.split("max_volume:").nth(1).unwrap().trim().trim_end_matches(" dB").parse().unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_microphone_on_its_own_track_is_mixed_in() {
    let Some(b) = bench().await else { return };
    // How OBS records with the mic kept apart: track 1 is the game (silent
    // here, stereo), track 2 the microphone (a tone, mono).
    let input = b.root.join("recording.mkv");
    let mut cmd = b.tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc2=s=640x360:r=30:d=4"])
        .args(["-f", "lavfi", "-i", "anullsrc=channel_layout=stereo:sample_rate=48000"])
        .args(["-f", "lavfi", "-i", "sine=frequency=660:sample_rate=48000:duration=4"])
        .args(["-map", "0:v", "-map", "1:a", "-map", "2:a", "-t", "4"])
        .args(["-c:v", "libx264", "-preset", "ultrafast", "-c:a", "aac", "-b:a", "96k"])
        .arg(&input);
    let out = ffmpeg::run(&mut cmd, Duration::from_secs(60)).await.unwrap();
    assert!(out.ok, "could not make the test recording: {}", out.stderr);
    let info = probe::probe(&b.tools, &input).await.unwrap();
    assert_eq!(info.audio_tracks, 2);

    let options = EncodeOptions { target_mb: 2.0, encoder: Some("libx264".into()), ..Default::default() };
    let (_, done) = b.engine.submit_and_wait(spec(&input, options.clone()));
    let mixed = done.await.unwrap().expect("the mixed encode should succeed");
    let out = probe::probe(&b.tools, &mixed.output).await.unwrap();
    assert_eq!((out.audio_tracks, out.audio_channels), (1, Some(2)), "one stereo track comes out");
    let loudest = max_volume(&b.tools, &mixed.output).await;
    // The tone is made at about -18 dB. amix's default would halve it to about
    // -24 dB; summed at full volume it stays near -18.
    assert!(loudest > -21.0, "the microphone should be heard at full volume, loudest sample {loudest} dB");
    assert!(mixed.size_bytes <= 2 * MB);

    // With mixing off only the silent game track is kept, as before.
    let first_only = EncodeOptions { mix_audio: false, ..options };
    let (_, done) = b.engine.submit_and_wait(spec(&input, first_only));
    let first = done.await.unwrap().expect("the first-track encode should succeed");
    let loudest = max_volume(&b.tools, &first.output).await;
    assert!(loudest < -60.0, "only the silent first track should be kept, loudest sample {loudest} dB");
}

/// When the one second of sound in a file's track `track` begins and ends, in seconds.
async fn heard_at(tools: &Tools, path: &Path, track: usize) -> (f64, f64) {
    let mut cmd = tools.ffmpeg();
    // Silence for every moment the track has none, or `silencedetect` counts only what is there.
    cmd.args(["-hide_banner", "-i"]).arg(path).args(["-map", &format!("0:a:{track}")]).args([
        "-af",
        "aresample=async=1:first_pts=0,silencedetect=n=-40dB:d=0.3",
        "-f",
        "null",
        "-",
    ]);
    let out = ffmpeg::run(&mut cmd, Duration::from_secs(60)).await.unwrap().stderr;
    let times = |label: &str| -> Vec<f64> {
        out.lines().filter_map(|l| l.split_once(label)?.1.split_whitespace().next()?.parse().ok()).collect()
    };
    // Silence, the sound, silence again.
    let (starts, ends) = (times("silence_start: "), times("silence_end: "));
    assert!(starts.len() == 2 && !ends.is_empty(), "one sound in the middle: {starts:?}, {ends:?}");
    (ends[0], starts[1])
}

/// `amix` joins what each track holds, whenever it was meant to play: a track
/// that started 3 s in, or had a 3 s hole, came out 3 s early.
#[tokio::test(flavor = "multi_thread")]
async fn mixed_tracks_keep_their_time() {
    let Some(b) = bench().await else { return };
    // Both have a silent first track and a second with one beep: in `late` it
    // starts 3 s in, in `hole` it has no packets from 3 to 6 s.
    let make = |inputs: [&str; 2], out: &str| {
        let mut cmd = b.tools.ffmpeg();
        cmd.args(["-y", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc2=s=640x360:r=30:d=12"])
            .args(["-f", "lavfi", "-i", "anullsrc=channel_layout=stereo:sample_rate=48000:d=12"])
            .args(["-itsoffset", inputs[0], "-f", "lavfi", "-i", inputs[1]])
            .args(["-map", "0", "-map", "1", "-map", "2", "-c:v", "libx264", "-preset", "ultrafast"])
            .args(["-pix_fmt", "yuv420p", "-c:a", "aac"])
            .arg(b.root.join(out));
        cmd
    };
    let mut punch = b.tools.ffmpeg();
    punch
        .args(["-y", "-loglevel", "error", "-i"])
        .arg(b.root.join("whole.mkv"))
        .args(["-map", "0", "-c", "copy", "-bsf:a:1", "noise=drop='between(pts*tb,3,6)'"])
        .arg(b.root.join("hole.mkv"));
    for mut cmd in [
        make(["3", "aevalsrc='0.5*sin(2*PI*880*t)*between(t,2,3)':s=48000:d=9"], "late.mp4"),
        make(["0", "aevalsrc='0.5*sin(2*PI*880*t)*between(t,8,9)':s=48000:d=12"], "whole.mkv"),
        punch,
    ] {
        let out = ffmpeg::run(&mut cmd, Duration::from_secs(60)).await.unwrap();
        assert!(out.ok, "could not make the clip: {}", out.stderr);
    }

    let options = EncodeOptions { target_mb: 2.0, encoder: Some("libx264".into()), ..Default::default() };
    let near = |(from, to): (f64, f64), at: f64| (from - at).abs() < 0.1 && (to - at - 1.0).abs() < 0.1;
    for (name, at) in [("late.mp4", 5.0), ("hole.mkv", 8.0)] {
        let input = b.root.join(name);
        let source = heard_at(&b.tools, &input, 1).await;
        assert!(near(source, at), "{name}: the source's beep is at {at} s: {source:?}");
        for trim in [None, Some(Trim { start: 1.0, end: 11.0 })] {
            let at = at - trim.map_or(0.0, |t| t.start);
            let job = JobSpec { trim, ..spec(&input, options.clone()) };
            let (_, done) = b.engine.submit_and_wait(job);
            let result = done.await.unwrap().unwrap_or_else(|e| panic!("{name}: {e}"));
            let heard = heard_at(&b.tools, &result.output, 0).await;
            assert!(near(heard, at), "{name}, trim {trim:?}: the beep belongs at {at} s: {heard:?}");
        }
    }
}

/// Sixteen and a half seconds with a white frame and a beep at 6 s and at
/// 14.5 s. The picture starts at 1.5 s and has a keyframe every three. The
/// beeps' track starts at 2 s and has a hole; a silent one after it is there
/// from the beginning.
async fn make_marked(tools: &Tools, path: &Path, encode: &[&str]) {
    let mut cmd = tools.ffmpeg();
    let marks = "drawbox=c=white:t=fill:enable='between(t,4.49,4.51)+between(t,12.99,13.01)'";
    let beeps = "aevalsrc='0.5*sin(2*PI*880*t)*(between(t,4,4.3)+between(t,12.5,12.8))':s=48000:d=14.5";
    cmd.args(["-y", "-loglevel", "error"])
        .args(["-itsoffset", "1.5", "-f", "lavfi", "-i", &format!("testsrc2=s=640x360:r=30:d=15,{marks}")])
        .args(["-itsoffset", "2", "-f", "lavfi", "-i", beeps])
        .args(["-f", "lavfi", "-i", "anullsrc=channel_layout=stereo:sample_rate=48000:d=16.5"])
        .args(["-map", "0", "-map", "1", "-map", "2", "-pix_fmt", "yuv420p", "-g", "90", "-sc_threshold", "1000000000"])
        .args(["-bsf:a:0", "noise=drop='between(pts*tb,9,11)'"])
        .args(encode)
        .arg(path);
    let out = ffmpeg::run(&mut cmd, Duration::from_secs(60)).await.unwrap();
    assert!(out.ok, "could not make {}: {}", path.display(), out.stderr);
}

/// When each frame of a result is shown, in order.
async fn shown_at(tools: &Tools, path: &Path) -> Vec<f64> {
    let mut cmd = tools.ffprobe();
    cmd.args(["-v", "error", "-select_streams", "v", "-show_entries", "packet=pts_time", "-of", "csv=p=0"]);
    let listed = ffmpeg::run(cmd.arg(path), Duration::from_secs(30)).await.unwrap().stdout;
    let mut times: Vec<f64> = listed.lines().filter_map(|l| l.trim_end_matches(',').parse().ok()).collect();
    times.sort_by(f64::total_cmp);
    times
}

/// FFmpeg seeks in an MPEG stream to the time asked for, not to a keyframe
/// before it, so a trim lost its picture up to the next keyframe, and all of
/// it after the last one.
#[tokio::test(flavor = "multi_thread")]
async fn a_trimmed_mpeg_stream_has_its_picture_from_the_first_frame() {
    let Some(b) = bench().await else { return };
    let h264 = ["-c:v", "libx264", "-preset", "veryfast", "-keyint_min", "90", "-c:a", "aac"];
    let mpeg2 = ["-c:v", "mpeg2video", "-bf", "2", "-b:v", "4M", "-c:a", "mp2"];
    for (name, encode) in [("clip.ts", &h264[..]), ("clip.mpg", &mpeg2)] {
        let input = b.root.join(name);
        make_marked(&b.tools, &input, encode).await;
        // The window's stills and strip read it the same way.
        let still = b.root.join("still.jpg");
        std::fs::write(&still, thumbs::frame(&b.tools, &input, 14.5, 360).await.unwrap()).unwrap();
        let shown = quarters(&b.tools, &still).await;
        assert!(shown.iter().all(|q| *q > 200.0), "{name}: the still at 14.5 s is the white frame: {shown:?}");
        let mut made = 0;
        thumbs::filmstrip(&b.tools, &input, 16.5, 5, 64, &b.root.join("cache"), |_, _| made += 1).await.unwrap();
        assert_eq!(made, 5, "{name}: no hole in the strip after the last keyframe");
        // Between keyframes, then after the last one. The track that begins first is left out by
        // the last three, and by the first of two passes, which must see the frames the second does.
        let twice = EncodeOptions { effort: Effort::Max, ..on_the_cpu() };
        let first_only = EncodeOptions { mix_audio: false, ..on_the_cpu() };
        let muted = EncodeOptions { audio: AudioChoice::None, ..on_the_cpu() };
        let sound_only = EncodeOptions { audio_only: true, audio: AudioChoice::Aac, ..first_only.clone() };
        for (what, start, end, options) in [
            ("between keyframes", 5.5, 11.5, on_the_cpu()),
            ("after the last", 14.0, 16.0, on_the_cpu()),
            ("in two passes, to the end", 14.0, 16.5, twice),
            ("without mixing", 14.0, 16.0, first_only),
            ("muted", 14.0, 16.0, muted),
            ("sound only", 14.0, 16.0, sound_only),
        ] {
            let what = format!("{name}, {what}");
            // An .mpg lists its tracks as they begin, so there the first alone is the silent one.
            let heard = options.audio != AudioChoice::None && (options.mix_audio || name == "clip.ts");
            let pictured = !options.audio_only;
            let trim = Some(Trim { start, end });
            let copy = std::fs::read(&input).unwrap();
            let (_, done) = b.engine.submit_and_wait(JobSpec { trim, replace_original: true, ..spec(&input, options) });
            let result = done.await.unwrap().unwrap_or_else(|e| panic!("{what}: {e}"));
            if pictured {
                let times = shown_at(&b.tools, &result.output).await;
                assert!(times[0] < 0.05, "{what}: the picture starts at {} s", times[0]);
                let wanted = (end - start) * 30.0;
                assert!((times.len() as f64 - wanted).abs() <= 2.0, "{what}: {} frames of {wanted}", times.len());
                let white = brightest_at(&b.tools, &result.output).await;
                assert!((white - 0.5).abs() < 0.05, "{what}: the white frame belongs at 0.5 s, it is at {white}");
            }
            if heard {
                let beep = heard_at(&b.tools, &result.output, 0).await;
                assert!((beep.0 - 0.5).abs() < 0.05, "{what}: the beep belongs at 0.5 s: {beep:?}");
            }
            assert!(result.short_of.is_none() && result.replaced_original, "{what}: nothing is missing");
            std::fs::write(&input, copy).unwrap();
        }
    }

    // One without whole keyframes: a refresh begins every 8.3 s and takes 4 to cross a wide picture.
    let refresh = b.root.join("refresh.ts");
    let mut cmd = b.tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc2=s=1920x176:r=30:d=25", "-pix_fmt", "yuv420p"])
        .args(["-c:v", "libx264", "-preset", "veryfast", "-x264-params", "intra-refresh=1:keyint=250"]);
    assert!(ffmpeg::run(cmd.arg(&refresh), Duration::from_secs(60)).await.unwrap().ok);
    let job = JobSpec { trim: Some(Trim { start: 19.2, end: 23.2 }), ..spec(&refresh, on_the_cpu()) };
    let (_, done) = b.engine.submit_and_wait(job);
    let times = shown_at(&b.tools, &done.await.unwrap().unwrap().output).await;
    assert!(times.len() >= 118 && times[0] < 0.05, "refreshed: {} frames from {:?} s", times.len(), times.first());

    // One whose picture dies a second into the trim: its frames keep only their length and
    // kind, so the copy still lists them.
    let dead = b.root.join("dead.mp4");
    make_marked(&b.tools, &dead, &h264).await;
    kill_track(&b.tools, &dead, "v", 15.0.., 5).await;
    let input = b.root.join("dead.ts");
    let mut cmd = b.tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-i"]).arg(&dead).args(["-map", "0", "-c", "copy"]).arg(&input);
    assert!(ffmpeg::run(&mut cmd, Duration::from_secs(30)).await.unwrap().ok);
    let trim = Some(Trim { start: 14.0, end: 16.5 });
    let (_, done) = b.engine.submit_and_wait(JobSpec { trim, replace_original: true, ..spec(&input, on_the_cpu()) });
    let result = done.await.unwrap().expect("what can be read is saved");
    assert!(input.exists() && !result.replaced_original, "the original stays");
    let stopped = result.stopped.expect("the picture stops");
    assert!(stopped.track == Track::Picture && (stopped.at - 1.0).abs() < 0.1, "{stopped:?}");
}

/// A MOV with two tones on two tracks, of which FFmpeg has no decoder for
/// those in `unreadable`: made as AAC, then renamed to `apac`, a spatial
/// format of Apple's.
async fn make_with_unreadable_sound(tools: &Tools, path: &Path, unreadable: &[usize]) {
    let mut cmd = tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc2=s=640x360:r=30:d=4"])
        .args(["-f", "lavfi", "-i", "sine=frequency=440:duration=4"])
        .args(["-f", "lavfi", "-i", "sine=frequency=880:duration=4"])
        .args(["-map", "0", "-map", "1", "-map", "2", "-c:v", "libx264", "-preset", "ultrafast"])
        .args(["-pix_fmt", "yuv420p", "-c:a", "aac"])
        .arg(path);
    let out = ffmpeg::run(&mut cmd, Duration::from_secs(60)).await.unwrap();
    assert!(out.ok, "could not make the test video: {}", out.stderr);

    let mut bytes = std::fs::read(path).unwrap();
    let find = |bytes: &[u8], name: &[u8], from: usize| {
        bytes[from..].windows(name.len()).position(|w| w == name).map(|at| from + at)
    };
    // The sound description box: one entry, then its size and name.
    let mut from = find(&bytes, b"moov", 0).unwrap();
    for track in 0..2 {
        let entry = (from..bytes.len() - 4)
            .find(|&at| bytes[at..].starts_with(b"mp4a") && bytes[at - 8..at - 4] == [0, 0, 0, 1])
            .expect("a sound track's entry");
        let esds = find(&bytes, b"esds", entry).expect("its decoder settings");
        if unreadable.contains(&track) {
            bytes[entry..entry + 4].copy_from_slice(b"apac");
            bytes[esds..esds + 4].copy_from_slice(b"dapa");
        }
        from = esds + 4;
    }
    std::fs::write(path, bytes).unwrap();

    for track in 0..2 {
        let mut cmd = tools.ffmpeg();
        cmd.arg("-i").arg(path).args(["-map", &format!("0:a:{track}"), "-f", "null", "-"]);
        let out = ffmpeg::run(&mut cmd, Duration::from_secs(60)).await.unwrap();
        assert_eq!(out.ok, !unreadable.contains(&track), "track {track}: {}", out.stderr);
    }
}

/// Mixing in a track FFmpeg has no decoder for failed the job on the GPU,
/// then on the CPU, and nothing was saved.
#[tokio::test(flavor = "multi_thread")]
async fn a_sound_track_ffmpeg_cant_decode_is_left_out() {
    let Some(b) = bench().await else { return };
    // The encoder is the automatic one, so a GPU must keep the job; Max is
    // two passes, where only the second has sound.
    let options = EncodeOptions { target_mb: 2.0, ..Default::default() };
    let two_pass = EncodeOptions { encoder: Some("libx264".into()), effort: Effort::Max, ..options.clone() };
    for (name, unreadable, options) in [
        ("second", &[1][..], &options),
        ("first", &[0], &options),
        ("both", &[0, 1], &options),
        ("two-pass", &[1], &two_pass),
    ] {
        let input = b.root.join(format!("{name}.mov"));
        make_with_unreadable_sound(&b.tools, &input, unreadable).await;
        let (id, done) = b.engine.submit_and_wait(spec(&input, options.clone()));
        let result = done.await.unwrap().unwrap_or_else(|e| panic!("{name}: {e}"));

        let events: Vec<_> = b.events.all().into_iter().filter(|e| e.id() == id).collect();
        let started = events.iter().find_map(|e| match e {
            JobEvent::Started { encoder, .. } => Some(encoder.clone()),
            _ => None,
        });
        assert_eq!(started.as_deref(), Some(result.encoder.as_str()), "{name}: stays on its encoder");
        assert!(!events.iter().any(|e| matches!(e, JobEvent::Fallback { .. })), "{name}: no hardware failure");
        assert!(
            events.iter().any(|e| matches!(e, JobEvent::Log { line, .. } if line.contains("Sub20 can't read"))),
            "{name}: the log says so"
        );
        assert!(result.size_bytes <= 2 * MB);

        let out = probe::probe(&b.tools, &result.output).await.unwrap();
        if unreadable.len() == 2 {
            assert!(!out.has_audio && out.has_video, "{name}: the video without sound");
        } else {
            assert_eq!(out.audio_tracks, 1, "{name}");
            let loudest = max_volume(&b.tools, &result.output).await;
            assert!(loudest > -21.0, "{name}: the other track is heard, loudest sample {loudest} dB");
        }
    }
    no_leftovers(&b.root);
}

#[tokio::test(flavor = "multi_thread")]
async fn bad_input_fails_with_a_readable_message() {
    let Some(b) = bench().await else { return };
    let input = b.root.join("notes.mp4");
    std::fs::write(&input, b"this is not a video").unwrap();
    let (_, done) = b.engine.submit_and_wait(spec(&input, EncodeOptions::default()));
    let Failure { message: error, passes } = done.await.unwrap().unwrap_err();
    assert!(error.starts_with("notes.mp4 couldn't be read as a video"), "{error}");
    assert!(!passes, "{error}");
    assert!(matches!(b.events.all().last(), Some(JobEvent::Failed { .. })));
}

#[tokio::test(flavor = "multi_thread")]
async fn filmstrip_and_preview_frames() {
    let Some(b) = bench().await else { return };
    let input = b.root.join("clip.mp4");
    make_source(&b.tools, &input, 6, "640x360").await;
    let cache = b.root.join("cache");
    let mut heard = Vec::new();
    let strip = thumbs::filmstrip(&b.tools, &input, 6.0, 12, 64, &cache, |i, path| heard.push((i, path.to_path_buf())))
        .await
        .unwrap();
    assert_eq!(strip.len(), 12);
    // Each thumbnail was announced once, as it was made, at its own place.
    heard.sort();
    assert_eq!(heard, strip.iter().cloned().enumerate().collect::<Vec<_>>());
    for path in &strip {
        let bytes = std::fs::read(path).unwrap();
        assert_eq!(&bytes[..2], &[0xFF, 0xD8], "{} is not a JPEG", path.display());
    }
    // A second call is served from the cache.
    let started = std::time::Instant::now();
    let again = thumbs::filmstrip(&b.tools, &input, 6.0, 12, 64, &cache, |_, _| {}).await.unwrap();
    assert_eq!(strip, again);
    assert!(started.elapsed() < Duration::from_millis(200));

    let frame = thumbs::frame(&b.tools, &input, 3.0, 360).await.unwrap();
    assert_eq!(&frame[..2], &[0xFF, 0xD8]);
}

#[tokio::test(flavor = "multi_thread")]
async fn folder_watch_compresses_new_files_and_moves_originals() {
    let Some(b) = bench().await else { return };
    let inbox = b.root.join("inbox");
    let outbox = b.root.join("outbox");
    std::fs::create_dir_all(&inbox).unwrap();
    // Already there before the watch starts: must be left alone.
    make_source(&b.tools, &inbox.join("old.mp4"), 2, "320x240").await;

    b.engine
        .settings()
        .update(|s| {
            s.profiles[0].options.target_mb = 0.2;
            s.watch.enabled = true;
            s.watch.folder = Some(inbox.clone());
            s.watch.output_mode = sub20_core::settings::OutputMode::Folder;
            s.watch.output_folder = Some(outbox.clone());
            s.watch.originals = Originals::Move;
            s.watch.existing = Existing::NewOnly;
            s.watch.stable_seconds = 2;
            s.watch.poll_seconds = 2;
            s.watch.compress = true;
        })
        .unwrap();
    let watcher = Watcher::new(
        b.engine.clone(),
        &b.root.join("data"),
        Arc::new(|arrival| assert!(!matches!(arrival, Arrival::Bench(_)), "a compressing watch benched a clip")),
    );
    watcher.reload();
    assert!(watcher.status().running, "{:?}", watcher.status().problem);
    // The first scan takes what's already there as the baseline; a file
    // moved in before it ends would be taken for one, so wait for it.
    let deadline = Instant::now() + Duration::from_secs(60);
    while watcher.status().last_scan == 0 && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_ne!(watcher.status().last_scan, 0, "the watch's first scan didn't end in 60 s");

    // Write elsewhere, then move in, like a finished download.
    let staging = b.root.join("new.mp4");
    make_source(&b.tools, &staging, 3, "320x240").await;
    std::fs::rename(&staging, inbox.join("new.mp4")).unwrap();

    // The watch counts a clip done or failed once it has finished with it
    // (encoded, original put away), so wait for that, however slow the
    // encode is on a busy machine; the deadline is only a backstop.
    let expected = outbox.join("new-0.2mb.mp4");
    let deadline = Instant::now() + Duration::from_secs(180);
    let status = loop {
        let status = watcher.status();
        if status.done + status.failed > 0 || Instant::now() > deadline {
            break status;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    };
    if status.done != 1 {
        let told: Vec<_> = b.events.all().into_iter().filter(|e| !matches!(e, JobEvent::Progress { .. })).collect();
        panic!("the watch didn't finish the clip in 180 s or failed it; {status:?}; events: {told:#?}");
    }
    assert!(expected.exists(), "the watch did not produce {}", expected.display());
    assert!(outbox.join("processed").join("new.mp4").exists(), "the original was not moved");
    assert!(!inbox.join("new.mp4").exists());
    assert!(inbox.join("old.mp4").exists(), "a file that was already there was touched");
    assert!(!outbox.join("old-0.2mb.mp4").exists());
    assert_eq!(b.engine.history().list()[0].origin, Origin::Watch);

    // Switching it off stops the loop.
    b.engine.settings().update(|s| s.watch.enabled = false).unwrap();
    watcher.reload();
    assert!(!watcher.status().running);
}

/// "Delete them" never bins an original whose result holds less than it did,
/// and still bins the others.
#[tokio::test(flavor = "multi_thread")]
async fn the_watch_keeps_an_original_that_gave_out() {
    let Some(b) = bench().await else { return };
    let inbox = b.root.join("inbox");
    std::fs::create_dir_all(&inbox).unwrap();
    make_truncated(&b.tools, &inbox.join("cut.mp4"), 10, 0.5).await;
    make_uneven(&b.tools, &inbox.join("dead.mp4"), 10, 10).await;
    kill_track(&b.tools, &inbox.join("dead.mp4"), "v", 5.0.., 0).await;
    make_uneven(&b.tools, &inbox.join("healthy.mp4"), 6, 9).await;
    b.engine
        .settings()
        .update(|s| {
            s.watch.enabled = true;
            s.watch.folder = Some(inbox.clone());
            s.watch.originals = Originals::Delete;
            s.watch.existing = Existing::ProcessExisting;
            s.watch.stable_seconds = 1;
            s.watch.poll_seconds = 1;
            s.watch.compress = true;
        })
        .unwrap();
    let watcher = Watcher::new(b.engine.clone(), &b.root.join("data"), Arc::new(|_| {}));
    watcher.reload();
    until(&watcher, "the question about them", |s| s.waiting == 3).await;
    watcher.decide(true);
    let deadline = Instant::now() + Duration::from_secs(180);
    while watcher.status().done + watcher.status().failed < 3 && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert_eq!(watcher.status().done, 3, "{:?}", watcher.status());
    assert!(inbox.join("cut.mp4").exists(), "an original that ends early was put in the bin");
    assert!(inbox.join("dead.mp4").exists(), "an original whose picture died was put in the bin");
    assert!(b.root.join("bin").join("healthy.mp4").exists(), "a healthy original stayed");
    b.engine.settings().update(|s| s.watch.enabled = false).unwrap();
    watcher.reload();
}

/// A watched clip whose job is canceled (Cancel all, a quit, an update) is
/// not recorded as failed: this session leaves it alone, and the next start
/// compresses it (code.md 3; before, it was never compressed).
#[tokio::test(flavor = "multi_thread")]
async fn a_canceled_watched_clip_is_compressed_at_the_next_start() {
    let Some(b) = bench().await else { return };
    let inbox = b.root.join("inbox");
    let outbox = b.root.join("outbox");
    std::fs::create_dir_all(&inbox).unwrap();
    b.engine
        .settings()
        .update(|s| {
            s.profiles[0].options.target_mb = 0.4;
            s.watch.enabled = true;
            s.watch.folder = Some(inbox.clone());
            s.watch.output_mode = sub20_core::settings::OutputMode::Folder;
            s.watch.output_folder = Some(outbox.clone());
            s.watch.originals = Originals::Keep;
            s.watch.existing = Existing::NewOnly;
            s.watch.stable_seconds = 1;
            s.watch.poll_seconds = 1;
            s.watch.compress = true;
        })
        .unwrap();
    let start = || {
        let watcher = Watcher::new(b.engine.clone(), &b.root.join("data"), Arc::new(|_| {}));
        watcher.reload();
        watcher
    };
    let until = |what: &str, done: &dyn Fn() -> bool| {
        let deadline = Instant::now() + Duration::from_secs(180);
        while !done() {
            assert!(Instant::now() < deadline, "{what} didn't happen in 180 s");
            std::thread::sleep(Duration::from_millis(50));
        }
    };
    let first = start();
    until("the first scan", &|| first.status().last_scan != 0);

    let staging = b.root.join("new.mp4");
    make_source(&b.tools, &staging, 10, "1280x720").await;
    std::fs::rename(&staging, inbox.join("new.mp4")).unwrap();
    let queued = || {
        b.events.all().into_iter().find_map(|e| match e {
            JobEvent::Queued { id, origin: Origin::Watch, .. } => Some(id),
            _ => None,
        })
    };
    until("the watch's job", &|| queued().is_some());
    assert!(b.engine.cancel(&queued().unwrap()));
    until("the cancel", &|| first.status().in_progress == 0 && b.engine.active() == 0);
    std::thread::sleep(Duration::from_secs(3)); // A few scans: this session leaves it alone.
    let status = first.status();
    assert_eq!((status.done, status.failed, b.engine.active()), (0, 0, 0), "{status:?}");

    // Quit, then start again.
    b.engine.settings().update(|s| s.watch.enabled = false).unwrap();
    first.reload();
    drop(first);
    b.engine.settings().update(|s| s.watch.enabled = true).unwrap();
    let second = start();
    until("the clip compressed at the next start", &|| second.status().done + second.status().failed > 0);
    assert_eq!(second.status().done, 1, "{:?}", second.status());
    assert!(outbox.join("new-0.4mb.mp4").exists());
    b.engine.settings().update(|s| s.watch.enabled = false).unwrap();
    second.reload();
}

/// A compressing watch over `inbox` whose results folder, `outbox`, is as good
/// as gone: a file is in its place (a folder that is only missing is made).
fn watch_with_nowhere_to_go(b: &Bench) -> impl Fn() -> Watcher + '_ {
    std::fs::create_dir_all(b.root.join("inbox")).unwrap();
    std::fs::write(b.root.join("outbox"), b"in the way").unwrap();
    b.engine
        .settings()
        .update(|s| {
            s.profiles[0].options.target_mb = 0.4;
            s.watch.enabled = true;
            s.watch.folder = Some(b.root.join("inbox"));
            s.watch.output_mode = sub20_core::settings::OutputMode::Folder;
            s.watch.output_folder = Some(b.root.join("outbox"));
            s.watch.originals = Originals::Keep;
            s.watch.existing = Existing::ProcessExisting;
            s.watch.stable_seconds = 2;
            s.watch.poll_seconds = 2;
            s.watch.compress = true;
        })
        .unwrap();
    || {
        let watcher = Watcher::new(b.engine.clone(), &b.root.join("data"), Arc::new(|_| {}));
        watcher.reload();
        watcher
    }
}

/// Waits for the watch's status to be as wanted.
async fn until(watcher: &Watcher, what: &str, wanted: impl Fn(&WatchStatus) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(180);
    while !wanted(&watcher.status()) {
        assert!(Instant::now() < deadline, "{what} didn't happen in 180 s: {:?}", watcher.status());
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Long enough for the watch to find a clip, let it settle and start on it.
const SEVERAL_SCANS: Duration = Duration::from_secs(7);

/// A clip that failed for want of a results folder is tried again after a
/// reload or at the next start, and never by a scan. One that can't be read as
/// a video never is, though its results folder was missing too.
#[tokio::test(flavor = "multi_thread")]
async fn a_watched_clip_that_had_nowhere_to_go_is_tried_again() {
    let Some(b) = bench().await else { return };
    let start = watch_with_nowhere_to_go(&b);
    let one = b.root.join("one.mp4");
    make_source(&b.tools, &one, 3, "640x360").await;
    let both_failed = |s: &WatchStatus| (s.failed, s.in_progress) == (2, 0);

    let first = start();
    until(&first, "the first scan", |s| s.last_scan != 0).await;
    std::fs::copy(&one, b.root.join("inbox/new.mp4")).unwrap();
    std::fs::write(b.root.join("inbox/notes.mp4"), b"this is not a video").unwrap();
    until(&first, "both failing", both_failed).await;
    tokio::time::sleep(SEVERAL_SCANS).await;
    assert!(both_failed(&first.status()), "a scan tried one again: {:?}", first.status());

    first.reload();
    assert_eq!(first.status().failed, 1, "only the clip is up for another try");
    until(&first, "the clip failing again", both_failed).await;
    drop(first);

    std::fs::remove_file(b.root.join("outbox")).unwrap();
    let second = start();
    until(&second, "the clip compressed at the next start", |s| s.done == 1).await;
    assert!(b.root.join("outbox/new-0.4mb.mp4").exists());
    tokio::time::sleep(SEVERAL_SCANS).await;
    let status = second.status();
    assert_eq!((status.done, status.failed, status.in_progress), (1, 0, 0), "the other one stays failed");
}

/// Choosing another results folder saves the clips still in line too: they fail
/// after the reload, by the settings from before it.
#[tokio::test(flavor = "multi_thread")]
async fn watched_clips_in_line_during_a_reload_are_tried_again() {
    let Some(b) = bench().await else { return };
    let start = watch_with_nowhere_to_go(&b);
    b.engine.settings().update(|s| s.parallel_jobs = 1).unwrap();
    let one = b.root.join("one.mp4");
    make_source(&b.tools, &one, 1, "320x180").await;
    let watcher = start();
    until(&watcher, "the first scan", |s| s.last_scan != 0).await;
    for n in 1..=PILE {
        std::fs::copy(&one, b.root.join(format!("inbox/clip{n}.mp4"))).unwrap();
    }
    until(&watcher, "the first failure", |s| s.failed > 0).await;
    b.engine.settings().update(|s| s.watch.output_folder = Some(b.root.join("elsewhere"))).unwrap();
    watcher.reload();
    until(&watcher, "every clip compressed", |s| (s.done, s.failed, s.in_progress) == (PILE as u32, 0, 0)).await;
}

/// More of them than `PILE` wait for the question at the next start, as clips
/// that arrived while Sub20 was closed do.
#[tokio::test(flavor = "multi_thread")]
async fn many_watched_clips_that_had_nowhere_to_go_are_asked_about() {
    let Some(b) = bench().await else { return };
    let start = watch_with_nowhere_to_go(&b);
    let many = PILE as u32 + 1;
    let one = b.root.join("one.mp4");
    make_source(&b.tools, &one, 1, "320x180").await;
    for n in 1..=many {
        std::fs::copy(&one, b.root.join(format!("inbox/clip{n}.mp4"))).unwrap();
    }
    let first = start();
    until(&first, "the first question", |s| s.waiting == many).await;
    first.decide(true);
    until(&first, "every clip failing", |s| (s.failed, s.in_progress) == (many, 0)).await;
    drop(first);

    let second = start();
    until(&second, "the question at the next start", |s| s.waiting == many).await;
    second.decide(false);
    drop(second);
    let third = start();
    tokio::time::sleep(SEVERAL_SCANS).await;
    let status = third.status();
    assert_eq!((status.waiting, status.failed, status.in_progress), (0, 0, 0), "skipped is for good: {status:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_typed_name_is_used_and_a_result_can_be_renamed() {
    let Some(b) = bench().await else { return };
    let input = b.root.join("clip.mp4");
    make_source(&b.tools, &input, 2, "640x360").await;
    let options = EncodeOptions { target_mb: 0.5, encoder: Some("libx264".into()), ..Default::default() };
    let job = JobSpec { output_name: Some("  for: discord.mp4 ".into()), ..spec(&input, options) };
    let (_, done) = b.engine.submit_and_wait(job);
    let result = done.await.unwrap().expect("the job should succeed");
    assert_eq!(result.output, b.root.join("for discord.mp4"));
    assert!(!result.replaced_original);
    assert!(input.exists(), "the original stays without Replace");

    let renamed = b.engine.rename_result(&result.output, "final cut").unwrap();
    assert_eq!(renamed, b.root.join("final cut.mp4"));
    assert!(renamed.exists() && !result.output.exists());
    assert_eq!(b.engine.history().list()[0].result.output, renamed, "history follows the rename");
    no_leftovers(&b.root);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_result_is_cut_where_asked_without_encoding_it_again() {
    let Some(b) = bench().await else { return };
    let input = b.root.join("clip.mp4");
    make_source(&b.tools, &input, 10, "640x360").await;
    let options = EncodeOptions { target_mb: 1.0, encoder: Some("libx264".into()), ..Default::default() };
    let (_, done) = b.engine.submit_and_wait(spec(&input, options));
    let result = done.await.unwrap().expect("the job should succeed");

    // A keyframe every two seconds, which players seek to.
    let keys = sub20_core::cut::keyframes(&b.tools, &result.output).await.unwrap();
    assert_eq!(keys.len(), 5, "keyframes at {keys:?}");
    assert!(keys.windows(2).all(|w| (w[1] - w[0] - 2.0).abs() < 0.05), "keyframes at {keys:?}");
    // An MP4 cut can start between them (an edit list), so the window has nothing to snap to.
    assert!(b.engine.keyframes(&result.output).await.unwrap().is_empty());

    // A fake bin, so the test leaves the real one alone.
    let bin = b.root.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let to_bin = |file: &Path| std::fs::rename(file, bin.join(file.file_name().unwrap()));
    let cut = b.engine.cut_result_with(&result.output, 3.1, 7.5, to_bin).await.unwrap();

    assert_eq!(cut.output, result.output, "the cut takes the result's name");
    assert_eq!(cut.start, 3.1, "the start stays where it was asked");
    assert!(cut.note.is_none());
    assert!(bin.join("clip-1mb.mp4").exists(), "the uncut file is in the bin");
    let info = probe::probe(&b.tools, &cut.output).await.unwrap();
    // The end lands within a few frames (B-frames are reordered past it).
    assert!((info.duration - 4.4).abs() < 0.15, "kept {} s, wanted 4.4", info.duration);
    assert!((cut.duration - info.duration).abs() < 0.01);
    assert_eq!(cut.size_bytes, std::fs::metadata(&cut.output).unwrap().len());
    assert!(cut.size_bytes < result.size_bytes * 7 / 10, "{} of {} bytes", cut.size_bytes, result.size_bytes);
    assert_eq!(info.video_codec.as_deref(), Some("h264"));
    assert_eq!(info.audio_codec.as_deref(), Some("aac"));
    let entry = &b.engine.history().list()[0];
    assert_eq!(
        (entry.result.size_bytes, entry.result.duration),
        (cut.size_bytes, cut.duration),
        "history follows the cut"
    );

    // Keeping all of it is not a cut.
    let whole = b.engine.cut_result_with(&cut.output, 0.0, 60.0, |_| Ok(())).await;
    assert!(whole.unwrap_err().to_string().contains("nothing to cut"));

    // A bin that refuses: both files stay.
    let kept = b
        .engine
        .cut_result_with(&cut.output, 0.0, 3.0, |_| Err(std::io::ErrorKind::PermissionDenied.into()))
        .await
        .unwrap();
    assert_ne!(kept.output, cut.output);
    assert!(kept.output.exists() && cut.output.exists());
    assert!(kept.note.unwrap().contains("both were kept"));
    no_leftovers(&b.root);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_matroska_result_is_cut_on_a_keyframe() {
    let Some(b) = bench().await else { return };
    let input = b.root.join("clip.mp4");
    make_source(&b.tools, &input, 10, "640x360").await;
    let options = EncodeOptions {
        target_mb: 1.0,
        encoder: Some("libx264".into()),
        container: Container::Mkv,
        ..Default::default()
    };
    let (_, done) = b.engine.submit_and_wait(spec(&input, options));
    let result = done.await.unwrap().expect("the job should succeed");

    // Matroska has no edit list, so the window snaps to these.
    let keys = b.engine.keyframes(&result.output).await.unwrap();
    assert_eq!(keys.len(), 5, "keyframes at {keys:?}");

    let cut = b.engine.cut_result_with(&result.output, 3.1, 7.5, |_| Ok(())).await.unwrap();
    assert_eq!(cut.start, 2.0, "the start moves back to the keyframe at 2 s");
    let info = probe::probe(&b.tools, &cut.output).await.unwrap();
    // Before, the seek went back a keyframe too far and this kept 7.6 s.
    assert!((info.duration - 5.5).abs() < 0.2, "kept {} s, wanted 5.5", info.duration);
    no_leftovers(&b.root);
}

/// What `make_tagged` writes into a clip.
const TAGS: [&str; 7] = [
    "Our street",
    "+51.5000-000.1200/",
    "Sam's phone",
    "At the door",
    // One comment, its lines like FFmpeg's own.
    "Filmed by Sam",
    "Stream #9:9: call Sam",
    "Error: Sam's number",
];

/// A clip that says where it was filmed: a title, a location, a comment of
/// several lines, a name on its sound track and a chapter.
async fn make_tagged(tools: &Tools, path: &Path) {
    let [title, location, track, chapter, comment @ ..] = TAGS;
    let comment = comment.join("\\\n");
    let tags = path.with_extension("txt");
    let text = format!(
        ";FFMETADATA1\ntitle={title}\nlocation={location}\ncomment={comment}\n[CHAPTER]\nTIMEBASE=1/1\nSTART=0\nEND=4\ntitle={chapter}\n"
    );
    std::fs::write(&tags, text).unwrap();
    let mut cmd = tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc2=s=640x360:r=30:d=4"])
        .args(["-f", "lavfi", "-i", "sine=frequency=440:duration=4", "-f", "ffmetadata", "-i"])
        .arg(&tags)
        .args(["-map", "0", "-map", "1", "-map_metadata", "2", "-map_chapters", "2"])
        .arg("-metadata:s:a:0")
        .arg(format!("handler_name={track}"))
        .args(["-c:v", "libx264", "-preset", "ultrafast", "-pix_fmt", "yuv420p", "-g", "30", "-c:a", "aac"])
        .arg(path);
    let out = ffmpeg::run(&mut cmd, Duration::from_secs(60)).await.unwrap();
    assert!(out.ok, "could not make the test video: {}", out.stderr);
    assert_eq!(left_in(tools, path).await, [&TAGS[..], &["a chapter"]].concat(), "the test video has them all");
}

/// Which of [`TAGS`] a file has, by its bytes (wherever they are) or by
/// FFprobe (an MP4's location is written in binary), and whether it has a
/// chapter, named or not.
async fn left_in(tools: &Tools, path: &Path) -> Vec<&'static str> {
    let mut cmd = tools.ffprobe();
    cmd.args(["-v", "error", "-show_format", "-show_streams", "-show_chapters"]).arg(path);
    let out = ffmpeg::run(&mut cmd, Duration::from_secs(30)).await.unwrap();
    assert!(out.ok && out.stdout.contains("[FORMAT]"), "FFprobe should read {}: {}", path.display(), out.stderr);
    let bytes = std::fs::read(path).unwrap();
    let has = |tag: &str| out.stdout.contains(tag) || bytes.windows(tag.len()).any(|w| w == tag.as_bytes());
    let mut left: Vec<_> = TAGS.into_iter().filter(|tag| has(tag)).collect();
    if out.stdout.contains("[CHAPTER]") {
        left.push("a chapter");
    }
    left
}

#[tokio::test(flavor = "multi_thread")]
async fn a_result_never_says_where_its_source_was_filmed() {
    let Some(b) = bench().await else { return };
    for (container, extension) in [(Container::Mp4, "mp4"), (Container::Mkv, "mkv")] {
        let input = b.root.join(format!("clip.{extension}"));
        make_tagged(&b.tools, &input).await;
        let options =
            EncodeOptions { target_mb: 1.0, encoder: Some("libx264".into()), container, ..Default::default() };
        let (_, done) = b.engine.submit_and_wait(spec(&input, options));
        let result = done.await.unwrap().expect("the job should succeed");
        assert_eq!(left_in(&b.tools, &result.output).await, [""; 0], "{extension} encode");

        // Cut the tagged clip itself: a result from before 0.9.7 is like it.
        let cut = b.engine.cut_result_with(&input, 0.0, 2.0, |file| std::fs::remove_file(file)).await.unwrap();
        assert_eq!(cut.output, input);
        assert_eq!(left_in(&b.tools, &cut.output).await, [""; 0], "{extension} cut");
    }
}

/// People paste Copy diagnostics in public, and FFmpeg prints a source's tags
/// in its log.
#[tokio::test(flavor = "multi_thread")]
async fn the_log_never_says_where_the_source_was_filmed() {
    let Some(b) = bench().await else { return };
    for (extension, codec) in [("mp4", &b"avc1"[..]), ("mkv", b"V_MPEG4/ISO/AVC")] {
        let good = b.root.join(format!("good.{extension}"));
        make_tagged(&b.tools, &good).await;
        // The same clip with its picture's codec renamed to none FFmpeg knows, so the job fails.
        let bad = b.root.join(format!("bad.{extension}"));
        let mut bytes = std::fs::read(&good).unwrap();
        for at in (0..bytes.len() - codec.len()).rev() {
            if bytes[at..].starts_with(codec) {
                bytes[at + codec.len() - 1] = b'Z';
            }
        }
        std::fs::write(&bad, bytes).unwrap();

        for input in [good, bad] {
            let options = EncodeOptions { target_mb: 1.0, encoder: Some("libx264".into()), ..Default::default() };
            let (id, done) = b.engine.submit_and_wait(spec(&input, options));
            let error = done.await.unwrap().err();
            assert_eq!(error.is_some(), input.ends_with(format!("bad.{extension}")), "{error:?}");

            let events = b.events.all();
            let log: Vec<String> = events
                .iter()
                .filter(|e| e.id() == id)
                .filter_map(|e| match e {
                    JobEvent::Log { line, .. } => Some(line.clone()),
                    _ => None,
                })
                .collect();
            let report = sub20_core::diagnostics::report(&sub20_core::diagnostics::Facts {
                app_version: "0",
                build: "test",
                system: "test",
                ffmpeg: None,
                ffmpeg_problem: None,
                report: None,
                settings: &Default::default(),
                crashes: None,
                job_log: &log,
                home: None,
            });
            for tag in TAGS {
                assert!(!report.contains(tag), "{tag:?} is in the report:\n{report}");
                assert!(!format!("{events:?}").contains(tag), "{tag:?} is in an event");
            }
            assert!(report.contains("Stream #0:0") && report.contains("Duration: 00:00:04"), "{report}");
            match error {
                // The message ends in FFmpeg's own words, and the log has them.
                Some(error) => {
                    let words = error.to_string();
                    let words = words.rsplit(": ").next().unwrap();
                    assert!(report.contains(words), "{words:?} isn't in the report:\n{report}");
                }
                None => assert!(report.contains("Stream mapping:\n  Stream #0:0 -> #0:0"), "{report}"),
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_damaged_recording_says_what_to_do() {
    let Some(b) = bench().await else { return };
    let input = b.root.join("recording.mp4");
    make_source(&b.tools, &input, 4, "640x360").await;
    // A recording cut off before it was finished: an MP4's index is written last.
    let bytes = std::fs::read(&input).unwrap();
    std::fs::write(&input, &bytes[..bytes.len() * 2 / 5]).unwrap();

    let (_, done) = b.engine.submit_and_wait(spec(&input, EncodeOptions::default()));
    let Failure { message: error, passes } = done.await.unwrap().unwrap_err();
    assert!(error.starts_with("recording.mp4 couldn't be read as a video"), "{error}");
    assert!(error.contains("still being recorded or copied"), "{error}");
    assert!(!passes, "{error}");
    no_leftovers(&b.root);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_source_moved_away_while_waiting_in_line_is_named() {
    let Some(b) = bench().await else { return };
    let first = b.root.join("first.mp4");
    let second = b.root.join("second.mp4");
    make_source(&b.tools, &first, 8, "1280x720").await;
    std::fs::copy(&first, &second).unwrap();
    b.engine.settings().update(|s| s.parallel_jobs = 1).unwrap();

    let options = EncodeOptions { target_mb: 2.0, encoder: Some("libx264".into()), ..EncodeOptions::default() };
    let (_, first_done) = b.engine.submit_and_wait(spec(&first, options.clone()));
    let (_, second_done) = b.engine.submit_and_wait(spec(&second, options));
    // The second waits behind the first; it is gone by the time its turn comes.
    std::fs::remove_file(&second).unwrap();

    first_done.await.unwrap().expect("the first job is unaffected");
    let Failure { message: error, passes } = second_done.await.unwrap().unwrap_err();
    assert_eq!(
        error,
        "second.mp4 isn't where it was any more: it was moved, renamed or deleted. Put it back and compress again."
    );
    assert!(passes, "{error}");
}

/// A bench whose sink also calls `when_started` as a job's encode is about to
/// begin: after the source was read, before FFmpeg runs.
async fn bench_with(when_started: impl Fn(&Path) + Send + Sync + 'static) -> Option<Bench> {
    let mut b = bench().await?;
    let (sink, root) = (b.events.clone(), b.root.clone());
    b.engine = engine_at(&b.root, move |event| {
        if matches!(event, JobEvent::Started { .. }) {
            when_started(&root);
        }
        sink.0.lock().unwrap().push(event);
    });
    Some(b)
}

/// The job ran FFmpeg once: no second try with CPU decoding, none on the CPU
/// encoder. Hardware decoding is on in these tests, so a machine without a GPU
/// has a try to spare too.
fn tried_once(b: &Bench) {
    let events = b.events.all();
    let runs =
        events.iter().filter(|e| matches!(e, JobEvent::Log { line, .. } if line.contains(" -progress "))).count();
    let told: Vec<_> = events.iter().filter(|e| !matches!(e, JobEvent::Progress { .. })).collect();
    assert_eq!(runs, 1, "{told:#?}");
    assert!(!events.iter().any(|e| matches!(e, JobEvent::Fallback { .. })), "{told:#?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_source_that_goes_is_not_tried_again() {
    let Some(b) = bench_with(|root| std::fs::remove_file(root.join("clip.mp4")).unwrap()).await else { return };
    let input = b.root.join("clip.mp4");
    make_source(&b.tools, &input, 3, "640x360").await;
    let options = EncodeOptions { hardware_decode: true, ..EncodeOptions::default() };
    let (_, done) = b.engine.submit_and_wait(spec(&input, options));
    let Failure { message: error, passes } = done.await.unwrap().unwrap_err();
    assert!(error.starts_with("clip.mp4 isn't where it was any more"), "{error}");
    assert!(passes, "{error}");
    tried_once(&b);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_results_folder_that_goes_is_not_tried_again() {
    let Some(b) = bench_with(|root| std::fs::remove_dir(root.join("results")).unwrap()).await else { return };
    let input = b.root.join("clip.mp4");
    make_source(&b.tools, &input, 3, "640x360").await;
    let options = EncodeOptions { hardware_decode: true, ..EncodeOptions::default() };
    let job = JobSpec { output_dir: Some(b.root.join("results")), ..spec(&input, options) };
    let (_, done) = b.engine.submit_and_wait(job);
    let Failure { message: error, passes } = done.await.unwrap().unwrap_err();
    assert!(error.starts_with("The folder for results"), "{error}");
    assert!(passes, "{error}");
    tried_once(&b);
}

/// The unfinished file is made a link to `/dev/full`, where every write
/// fails as on a full disk.
#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread")]
async fn a_full_disk_is_not_tried_again() {
    let fill = |root: &Path| {
        let scratch = std::fs::read_dir(root.join("work")).unwrap().flatten().next().unwrap().path();
        let partial = std::fs::read_to_string(scratch.join("partial.txt")).unwrap();
        std::os::unix::fs::symlink("/dev/full", partial.trim()).unwrap();
    };
    let Some(b) = bench_with(fill).await else { return };
    let input = b.root.join("clip.mp4");
    make_source(&b.tools, &input, 3, "640x360").await;
    let options = EncodeOptions { hardware_decode: true, ..EncodeOptions::default() };
    let (_, done) = b.engine.submit_and_wait(spec(&input, options));
    let Failure { message: error, passes } = done.await.unwrap().unwrap_err();
    assert!(error.starts_with("The disk is full"), "{error}");
    assert!(passes, "{error}");
    tried_once(&b);
    no_leftovers(&b.root);
}

/// A clip whose file ends at `part` of its bytes, though it still states its
/// full length: a copy or a download that stopped.
async fn make_truncated(tools: &Tools, path: &Path, seconds: u32, part: f64) {
    let whole = path.with_extension("whole.mp4");
    make_source(tools, &whole, seconds, "640x360").await;
    let mut cmd = tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-i"]).arg(&whole).args(["-c", "copy", "-movflags", "+faststart"]);
    // A MOV also gets a timecode track, whose one packet spans the clip.
    if path.extension().is_some_and(|e| e == "mov") {
        cmd.args(["-timecode", "00:00:00:00"]);
    }
    cmd.arg(path);
    let out = ffmpeg::run(&mut cmd, Duration::from_secs(60)).await.unwrap();
    assert!(out.ok, "{}", out.stderr);
    std::fs::remove_file(&whole).unwrap();
    let bytes = std::fs::read(path).unwrap();
    std::fs::write(path, &bytes[..(bytes.len() as f64 * part) as usize]).unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_source_that_ends_early_is_never_replaced() {
    let Some(b) = bench().await else { return };
    let recording = b.root.join("recording.mov");
    make_truncated(&b.tools, &recording, 10, 0.55).await;
    let job = JobSpec { replace_original: true, ..spec(&recording, on_the_cpu()) };
    let (_, done) = b.engine.submit_and_wait(job);
    let result = done.await.unwrap().expect("what can be read is saved");
    assert!(recording.exists() && !result.replaced_original, "its timecode hides that it was cut off");
    assert_eq!((result.short_of, result.stopped), (Some(10.0), None));

    let input = b.root.join("clip.mp4");
    make_truncated(&b.tools, &input, 10, 0.5).await;
    let before = std::fs::read(&input).unwrap();

    let job = JobSpec { replace_original: true, ..spec(&input, EncodeOptions::default()) };
    let (_, done) = b.engine.submit_and_wait(job);
    let result = done.await.unwrap().expect("what can be read is saved");
    assert!(std::fs::read(&input).is_ok_and(|now| now == before), "the original stays where it was");
    assert!(!result.replaced_original);
    assert_eq!(result.output, b.root.join("clip-20mb.mp4"));
    assert_eq!((result.short_of, result.stopped), (Some(10.0), None));
    let length = probe::probe(&b.tools, &result.output).await.unwrap().duration;
    assert!(length < 7.0, "{length}");
    assert!((result.duration - length).abs() < 0.2, "says {}, is {length}", result.duration);

    // A trim that begins after the last readable frame has nothing to save.
    let job = JobSpec { trim: Some(Trim { start: 8.0, end: 9.5 }), ..spec(&input, EncodeOptions::default()) };
    let (_, done) = b.engine.submit_and_wait(job);
    let Failure { message: error, passes } = done.await.unwrap().unwrap_err();
    assert!(error.starts_with("clip.mp4 couldn't be read as a video"), "{error}");
    assert!(!passes, "{error}");
    no_leftovers(&b.root);
}

/// A clip whose picture and sound have lengths of their own.
async fn make_uneven(tools: &Tools, path: &Path, picture: u32, sound: u32) {
    let mut cmd = tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-f", "lavfi", "-i", &format!("testsrc2=s=640x360:r=30:d={picture}")])
        .args(["-f", "lavfi", "-i", &format!("sine=frequency=440:duration={sound}")])
        .args(["-c:v", "libx264", "-preset", "ultrafast", "-c:a", "aac"]);
    let out = ffmpeg::run(cmd.arg(path), Duration::from_secs(60)).await.unwrap();
    assert!(out.ok, "{}", out.stderr);
}

/// Zeroes one track's data in a `span` of seconds, but for the first `keep`
/// bytes of each packet. The index still lists it.
async fn kill_track(tools: &Tools, path: &Path, track: &str, span: impl RangeBounds<f64>, keep: usize) {
    let mut cmd = tools.ffprobe();
    cmd.args(["-v", "error", "-select_streams", track, "-show_entries", "packet=pts_time,size,pos", "-of", "csv=p=0"]);
    let out = ffmpeg::run(cmd.arg(path), Duration::from_secs(30)).await.unwrap();
    let mut bytes = std::fs::read(path).unwrap();
    for line in out.stdout.lines() {
        let mut fields = line.split(',');
        let (at, size, pos) = (fields.next().unwrap(), fields.next().unwrap(), fields.next().unwrap());
        if span.contains(&at.parse::<f64>().unwrap()) {
            let (pos, size): (usize, usize) = (pos.parse().unwrap(), size.parse().unwrap());
            bytes[pos + keep..pos + size].fill(0);
        }
    }
    std::fs::write(path, bytes).unwrap();
}

/// Copies `from` as a recorder that writes a frame only when the screen
/// changes would: nothing new from 5 s on, the last frame held for 7 s.
async fn make_held(tools: &Tools, from: &Path, path: &Path) {
    let mut cmd = tools.ffmpeg();
    let hold = "noise=drop=gte(pts*tb\\,5),setts=duration=if(gte(PTS*TB\\,4.96)\\,7/TB\\,DURATION)";
    cmd.args(["-y", "-loglevel", "error", "-i"]).arg(from).args(["-c", "copy", "-bsf:v", hold]).arg(path);
    let out = ffmpeg::run(&mut cmd, Duration::from_secs(60)).await.unwrap();
    assert!(out.ok, "{}", out.stderr);
}

/// Twelve seconds of sound over a picture that stands still from 5 s to two
/// last frames at the end.
async fn make_still(tools: &Tools, path: &Path) {
    let mut cmd = tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc2=s=640x360:r=30:d=12"])
        .args(["-f", "lavfi", "-i", "sine=frequency=440:duration=12"])
        .args(["-vf", "select='lt(t,5)+gte(t,11.9)'", "-fps_mode", "vfr", "-c:v", "libx264", "-c:a", "aac"]);
    let out = ffmpeg::run(cmd.arg(path), Duration::from_secs(60)).await.unwrap();
    assert!(out.ok, "{}", out.stderr);
}

/// Twelve seconds of sound over a screen that stands still from 3 to 7 s, for
/// which there is no frame.
async fn make_with_still(tools: &Tools, path: &Path, b_frames: &str) {
    let mut cmd = tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc2=s=320x180:r=30:d=12"])
        .args(["-f", "lavfi", "-i", "sine=frequency=440:duration=12", "-vf", "select='not(between(t,3.01,6.99))'"])
        .args(["-fps_mode", "vfr", "-c:v", "libx264", "-g", "60", "-bf", b_frames, "-c:a", "aac"]);
    let out = ffmpeg::run(cmd.arg(path), Duration::from_secs(60)).await.unwrap();
    assert!(out.ok, "{}", out.stderr);
}

/// Copies `from` into another container or without a track.
async fn copy(tools: &Tools, from: &Path, options: &[&str], path: &Path) {
    let mut cmd = tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-i"]).arg(from).args(["-c", "copy"]).args(options).arg(path);
    let out = ffmpeg::run(&mut cmd, Duration::from_secs(60)).await.unwrap();
    assert!(out.ok, "{}", out.stderr);
}

/// Cuts a stretch out of a file, as a copy that lost part of it does.
async fn punch(tools: &Tools, path: &Path, span: Range<f64>) {
    let mut cmd = tools.ffprobe();
    cmd.args(["-v", "error", "-show_entries", "packet=pts_time,pos", "-of", "csv=p=0"]);
    let listed = ffmpeg::run(cmd.arg(path), Duration::from_secs(30)).await.unwrap().stdout;
    let packets = listed.lines().filter_map(|line| line.split_once(','));
    let places =
        packets.filter_map(|(at, pos)| Some((at.parse().ok()?, pos.split(',').next()?.trim().parse::<usize>().ok()?)));
    let lost: Vec<usize> = places.filter(|(at, _)| span.contains(at)).map(|(_, pos)| pos).collect();
    let mut bytes = std::fs::read(path).unwrap();
    bytes.drain(*lost.iter().min().unwrap()..*lost.iter().max().unwrap());
    std::fs::write(path, bytes).unwrap();
}

/// Copies `from` in pieces of a second, as a saved stream is, and leaves out
/// the sixth to the tenth.
async fn lose_fragments(tools: &Tools, from: &Path, path: &Path) {
    let flags = "empty_moov+default_base_moof";
    copy(tools, from, &["-movflags", flags, "-frag_duration", "1000000"], path).await;
    let (bytes, mut kept, mut at, mut pieces) = (std::fs::read(path).unwrap(), Vec::new(), 0, 0);
    while at < bytes.len() {
        let size = u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
        pieces += usize::from(&bytes[at + 4..at + 8] == b"moof");
        if !(6..=10).contains(&pieces) {
            kept.extend(&bytes[at..at + size]);
        }
        at += size;
    }
    assert!(pieces > 10 && kept.len() < bytes.len(), "{pieces} pieces");
    std::fs::write(path, kept).unwrap();
}

/// libx264 by name, so every machine runs the same encode.
fn on_the_cpu() -> EncodeOptions {
    EncodeOptions { encoder: Some("libx264".into()), ..EncodeOptions::default() }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_track_that_dies_under_the_other_never_costs_the_original() {
    let Some(b) = bench().await else { return };
    for (name, killed, track) in [("picture", "v", Track::Picture), ("sound", "a", Track::Sound)] {
        let input = b.root.join(format!("{name}.mp4"));
        make_uneven(&b.tools, &input, 12, 12).await;
        kill_track(&b.tools, &input, killed, 5.0.., 0).await;
        let before = std::fs::read(&input).unwrap();

        let job = JobSpec { replace_original: true, ..spec(&input, on_the_cpu()) };
        let (_, done) = b.engine.submit_and_wait(job);
        let result = done.await.unwrap().expect("what can be read is saved");
        assert!(std::fs::read(&input).is_ok_and(|now| now == before), "{name}: the original stays where it was");
        assert!(!result.replaced_original, "{name}");
        assert_eq!(result.output, b.root.join(format!("{name}-20mb.mp4")));
        assert_eq!((result.short_of, result.duration), (Some(12.0), 12.0), "{name}: the file is as long as planned");
        let stopped = result.stopped.unwrap_or_else(|| panic!("{name}: not said"));
        assert_eq!(stopped.track, track);
        assert!((stopped.at - 5.0).abs() < 0.1, "{name}: {}", stopped.at);
    }

    // The other one ends a little early itself, which is healthy: still one track stops.
    let (whole, input) = (b.root.join("whole.mp4"), b.root.join("both.mp4"));
    make_uneven(&b.tools, &whole, 12, 12).await;
    copy(&b.tools, &whole, &["-bsf:a", "noise=drop=gte(pts*tb\\,11.7)"], &input).await;
    kill_track(&b.tools, &input, "v", 11.3.., 0).await;
    let (_, done) = b.engine.submit_and_wait(JobSpec { replace_original: true, ..spec(&input, on_the_cpu()) });
    let result = done.await.unwrap().unwrap();
    assert!(input.exists() && result.short_of == Some(12.0), "{result:?}");
    assert_eq!(result.stopped.map(|stopped| stopped.track), Some(Track::Picture), "{result:?}");
    assert!(!b.root.join("bin").exists());
    no_leftovers(&b.root);
}

/// A result can come out with no picture at all. MKV and fragmented MP4 then
/// have an empty track, which FFprobe says is as long as the file.
#[tokio::test(flavor = "multi_thread")]
async fn a_result_without_its_picture_never_costs_the_original() {
    let Some(b) = bench().await else { return };
    // Six seconds of picture, then none that can be read: a trim from there on has only sound.
    let dead = b.root.join("dead.mp4");
    make_uneven(&b.tools, &dead, 12, 12).await;
    let mut cmd = b.tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-i"]).arg(&dead).args(["-c:v", "libx264", "-g", "9999", "-c:a", "copy"]);
    let one_keyframe = b.root.join("one-keyframe.mp4");
    let out = ffmpeg::run(cmd.arg(&one_keyframe), Duration::from_secs(60)).await.unwrap();
    assert!(out.ok, "{}", out.stderr);
    kill_track(&b.tools, &one_keyframe, "v", 5.0.., 0).await;
    let held = b.root.join("held.mp4");
    make_held(&b.tools, &dead, &held).await;
    // FLV can't say that a frame is held: its next one is only at 11.9 s.
    let still = b.root.join("still.flv");
    make_still(&b.tools, &still).await;
    // Its picture ends at 5 s, so nothing is missing. The original has one all the same.
    let over = b.root.join("over.mp4");
    make_uneven(&b.tools, &over, 5, 12).await;
    // One frame after a long still: with B-frames this MP4 says that its picture ends at 5.07 s.
    let one_after = b.root.join("one-after.mp4");
    let mut cmd = b.tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc2=s=320x180:r=30:d=40.0333"])
        .args(["-f", "lavfi", "-i", "sine=frequency=440:duration=40.0333"])
        .args(["-vf", "select='not(between(t,5.01,39.99))'", "-fps_mode", "vfr", "-c:v", "libx264", "-bf", "3"]);
    assert!(ffmpeg::run(cmd.args(["-c:a", "aac"]).arg(&one_after), Duration::from_secs(60)).await.unwrap().ok);

    let mkv = EncodeOptions { container: Container::Mkv, ..on_the_cpu() };
    let fragmented = EncodeOptions { fast_finalize: true, ..on_the_cpu() };
    // Half a second is the shortest trim the window allows.
    for (what, input, options, end) in [
        ("dead, MP4", &one_keyframe, on_the_cpu(), 11.0),
        ("dead, half a second", &one_keyframe, on_the_cpu(), 6.5),
        ("dead, MKV", &one_keyframe, mkv.clone(), 11.0),
        ("dead, fragmented MP4", &one_keyframe, fragmented, 11.0),
        ("inside a held frame, MP4", &held, on_the_cpu(), 11.0),
        ("inside a held frame, half a second", &held, on_the_cpu(), 6.5),
        ("inside a held frame, MKV", &held, mkv, 11.0),
        ("inside a held frame, from FLV", &still, on_the_cpu(), 11.0),
        ("after the picture's end", &over, on_the_cpu(), 11.0),
        ("before one last frame", &one_after, on_the_cpu(), 16.0),
    ] {
        let trim = Some(Trim { start: 6.0, end });
        let job = JobSpec { replace_original: true, trim, ..spec(input, options) };
        let (_, done) = b.engine.submit_and_wait(job);
        let result = done.await.unwrap().unwrap_or_else(|e| panic!("{what}: {e}"));
        assert!(input.exists() && !result.replaced_original, "{what}: the original stays");
        assert_eq!(result.short_of, Some(end - 6.0), "{what}");
        // FFmpeg 6.1 fills the time with the still's next picture, where 9.0 leaves the picture out.
        let mut cmd = b.tools.ffprobe();
        cmd.args(["-v", "error", "-count_packets", "-select_streams", "v", "-of", "csv=p=0"])
            .args(["-show_entries", "stream=nb_read_packets"])
            .arg(&result.output);
        let counted = ffmpeg::run(&mut cmd, Duration::from_secs(30)).await.unwrap().stdout;
        let filled =
            [&still, &one_after].contains(&input) && counted.trim().parse::<u32>().is_ok_and(|pictures| pictures > 0);
        let stopped = (!filled).then_some(Stopped { track: Track::Picture, at: 0.0 });
        assert_eq!(result.stopped, stopped, "{what}: {counted}");
    }
}

/// The other way round: nothing is missing from these, so nothing is said and
/// Replace works, though a track ends long before the length the file states.
#[tokio::test(flavor = "multi_thread")]
async fn a_track_that_simply_ends_first_is_healthy() {
    let Some(b) = bench().await else { return };
    let muted = EncodeOptions { audio: AudioChoice::None, ..on_the_cpu() };
    let sound_only = EncodeOptions { audio_only: true, ..on_the_cpu() };
    let copied_to = |name: &'static str, from: &'static str| {
        let (tools, root) = (b.tools.clone(), b.root.clone());
        async move { copy(&tools, &root.join(from), &[], &root.join(name)).await }
    };
    make_uneven(&b.tools, &b.root.join("picture-first.mp4"), 8, 12).await;
    make_uneven(&b.tools, &b.root.join("sound-first.mp4"), 12, 8).await;
    // FLV states no length for a track, and Matroska states it in a tag.
    copied_to("unstated.flv", "picture-first.mp4").await;
    copied_to("tagged.mkv", "picture-first.mp4").await;
    copied_to("muted.mp4", "picture-first.mp4").await;
    copied_to("sound-only.mp4", "sound-first.mp4").await;
    make_held(&b.tools, &b.root.join("picture-first.mp4"), &b.root.join("held.mp4")).await;
    // libx264's result of this one states its picture 7 s short.
    make_still(&b.tools, &b.root.join("still.mp4")).await;
    // A track that begins at 5 s, for a trim that ends before it.
    let mut cmd = b.tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-i"]).arg(b.root.join("picture-first.mp4"));
    cmd.args(["-itsoffset", "5", "-i"]).arg(b.root.join("sound-first.mp4"));
    cmd.args(["-map", "0:v", "-map", "1:a", "-c", "copy"]).arg(b.root.join("late-sound.mp4"));
    let out = ffmpeg::run(&mut cmd, Duration::from_secs(60)).await.unwrap();
    assert!(out.ok, "{}", out.stderr);

    for (name, options, length) in [
        ("picture-first.mp4", on_the_cpu(), 12.0),
        ("sound-first.mp4", on_the_cpu(), 12.0),
        ("unstated.flv", on_the_cpu(), 12.0),
        ("tagged.mkv", on_the_cpu(), 12.0),
        ("held.mp4", on_the_cpu(), 12.0),
        ("still.mp4", on_the_cpu(), 12.0),
        ("late-sound.mp4", on_the_cpu(), 4.0),
        ("muted.mp4", muted, 8.0),
        ("sound-only.mp4", sound_only, 8.0),
    ] {
        let trim = (name == "late-sound.mp4").then_some(Trim { start: 0.0, end: length });
        let job = JobSpec { replace_original: true, trim, ..spec(&b.root.join(name), options) };
        let (_, done) = b.engine.submit_and_wait(job);
        let result = done.await.unwrap().unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!((result.short_of, result.stopped), (None, None), "{name}");
        assert!((result.duration - length).abs() < 0.1, "{name}: says {}", result.duration);
        assert!(result.replaced_original && b.root.join("bin").join(name).exists(), "{name}: Replace works");
    }
}

/// A screen that stands still where a trim begins, and frames that are missing
/// there, look the same. FFmpeg begins with the next picture either way, or
/// saves none. One that ends where frames are missing is shorter.
#[tokio::test(flavor = "multi_thread")]
async fn a_trim_into_a_gap_never_costs_the_original() {
    let Some(b) = bench().await else { return };
    let at = |name: &str| b.root.join(name);
    make_with_still(&b.tools, &at("still.mp4"), "0").await;
    make_with_still(&b.tools, &at("still-b.mp4"), "3").await;
    copy(&b.tools, &at("still.mp4"), &[], &at("still.mkv")).await;
    copy(&b.tools, &at("still.mp4"), &[], &at("still.ts")).await;
    let mut cmd = b.tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc2=s=320x180:r=30:d=20"]).args([
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=440:duration=20",
        "-c:v",
        "libx264",
        "-g",
        "30",
        "-c:a",
        "aac",
    ]);
    assert!(ffmpeg::run(cmd.arg(at("whole.mp4")), Duration::from_secs(60)).await.unwrap().ok);
    for name in ["hole.ts", "hole.mkv"] {
        copy(&b.tools, &at("whole.mp4"), &[], &at(name)).await;
        punch(&b.tools, &at(name), 5.4..9.9).await;
    }
    // A microphone on a track of its own. Mixed, the hole in the sound is filled with silence.
    for name in ["mic.ts", "mic.mkv"] {
        copy(&b.tools, &at("whole.mp4"), &["-map", "0", "-map", "0:a"], &at(name)).await;
        punch(&b.tools, &at(name), 5.4..9.9).await;
    }
    lose_fragments(&b.tools, &at("whole.mp4"), &at("hole.mp4")).await;

    let muted = EncodeOptions { audio: AudioChoice::None, ..on_the_cpu() };
    let (starts, stops, ends) = ("may start wrong", "the picture stops", "ends early");
    for (name, start, end, options, says) in [
        ("still.mp4", 5.0, 10.0, on_the_cpu(), starts),
        ("still.mp4", 5.0, 10.0, muted.clone(), starts),
        ("still-b.mp4", 5.0, 10.0, on_the_cpu(), starts),
        ("still.mkv", 5.0, 10.0, on_the_cpu(), starts),
        ("still.ts", 5.0, 10.0, on_the_cpu(), starts),
        ("hole.mkv", 6.5, 12.0, on_the_cpu(), starts),
        ("hole.mp4", 6.5, 12.0, on_the_cpu(), starts),
        ("hole.ts", 6.5, 12.0, on_the_cpu(), starts),
        // Wholly inside: FFmpeg 9.0 saves nothing, and 6.1 fills the time with the next picture,
        // with sound or without.
        ("hole.mkv", 6.5, 8.5, on_the_cpu(), ""),
        ("hole.mp4", 6.5, 8.5, on_the_cpu(), ""),
        ("hole.ts", 2.0, 6.0, on_the_cpu(), ends),
        ("hole.ts", 2.0, 6.0, muted, ends),
        ("hole.mp4", 4.0, 8.0, on_the_cpu(), ends),
        ("mic.ts", 2.0, 7.0, on_the_cpu(), stops),
        ("mic.mkv", 2.0, 7.0, on_the_cpu(), stops),
    ] {
        let what = format!("{name} {start} to {end}, {:?}", options.audio);
        let trim = Some(Trim { start, end });
        let job = JobSpec { replace_original: true, trim, ..spec(&at(name), options) };
        let (_, done) = b.engine.submit_and_wait(job);
        let result = done.await.unwrap();
        assert!(at(name).exists() && !b.root.join("bin").exists(), "{what}: the original stays, {result:?}");
        let Ok(result) = result else {
            assert!(says.is_empty(), "{what}: {result:?}");
            continue;
        };
        assert_eq!(result.short_of, Some(end - start), "{what}");
        let said = match result.stopped {
            Some(stopped) => ["the sound stops", stops][usize::from(stopped.track == Track::Picture)],
            None => [ends, starts][usize::from(result.duration == end - start)],
        };
        assert!(says.is_empty() || said == says, "{what}: says {said}, {} long", result.duration);
    }
}

/// Damage that leaves the index whole: the frames where the trim begins are
/// listed, and can't be read.
#[tokio::test(flavor = "multi_thread")]
async fn a_trim_into_a_dead_picture_never_costs_the_original() {
    let Some(b) = bench().await else { return };
    let input = b.root.join("dead.mp4");
    make_uneven(&b.tools, &input, 12, 12).await;
    kill_track(&b.tools, &input, "v", 4.4..8.5, 0).await;
    let trim = Some(Trim { start: 5.0, end: 12.0 });
    let (_, done) = b.engine.submit_and_wait(JobSpec { replace_original: true, trim, ..spec(&input, on_the_cpu()) });
    let result = done.await.unwrap().expect("what can be read is saved");
    let mut cmd = b.tools.ffprobe();
    cmd.args(["-v", "error", "-select_streams", "v", "-show_entries", "packet=pts_time", "-of", "csv=p=0"]);
    let listed = ffmpeg::run(cmd.arg(&result.output), Duration::from_secs(30)).await.unwrap().stdout;
    let first: f64 = listed.lines().next().unwrap().trim_matches(',').parse().unwrap();
    if first < 0.5 {
        return; // FFmpeg 6.1 fills the time with the next picture, and nothing gives it away.
    }
    assert!(input.exists() && !result.replaced_original, "the original stays");
    assert_eq!((result.short_of, result.stopped, result.duration), (Some(7.0), None, 7.0));
}

/// The other way round: a recorder that writes a frame only when the screen
/// changes leaves gaps in a healthy clip.
#[tokio::test(flavor = "multi_thread")]
async fn a_clip_with_stills_is_healthy() {
    let Some(b) = bench().await else { return };
    let at = |name: &str| b.root.join(name);
    make_with_still(&b.tools, &at("still.mp4"), "0").await;
    make_with_still(&b.tools, &at("still-b.mp4"), "3").await;
    for name in ["still.mkv", "still.ts", "still.flv"] {
        copy(&b.tools, &at("still.mp4"), &[], &at(name)).await;
    }
    copy(&b.tools, &at("still.mp4"), &["-an"], &at("silent.mp4")).await;
    let mut cmd = b.tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc2=s=320x180:r=1:d=12", "-c:v", "libx264"]);
    assert!(ffmpeg::run(cmd.arg(at("slow.mp4")), Duration::from_secs(60)).await.unwrap().ok);
    make_uneven(&b.tools, &at("picture-first.mp4"), 8, 12).await;
    let mut cmd = b.tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-i"]).arg(at("picture-first.mp4")).args(["-itsoffset", "5", "-i"]);
    cmd.arg(at("picture-first.mp4")).args(["-map", "0:a", "-map", "1:v", "-c", "copy"]).arg(at("late-picture.mp4"));
    assert!(ffmpeg::run(&mut cmd, Duration::from_secs(60)).await.unwrap().ok);
    // FFprobe says that the picture of these two begins at 0.
    copy(&b.tools, &at("late-picture.mp4"), &[], &at("late-picture.mkv")).await;
    copy(&b.tools, &at("late-picture.mp4"), &[], &at("late-picture.ts")).await;
    // Cut without encoding: the keyframe it begins on is from before its first moment.
    let mut cmd = b.tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-ss", "8.3", "-i"]).arg(at("still-b.mp4")).args(["-c", "copy"]);
    assert!(ffmpeg::run(cmd.arg(at("cut.mp4")), Duration::from_secs(60)).await.unwrap().ok);

    let muted = EncodeOptions { audio: AudioChoice::None, ..on_the_cpu() };
    for (name, start, end, options) in [
        // On the frame before the still, and up to somewhere inside it.
        ("still.mp4", 3.0, 9.0, on_the_cpu()),
        ("still-b.mp4", 3.0, 9.0, on_the_cpu()),
        ("still.mkv", 3.0, 9.0, on_the_cpu()),
        ("still.ts", 3.0, 9.0, on_the_cpu()),
        ("still.flv", 3.0, 9.0, on_the_cpu()),
        ("still.mp4", 1.0, 5.0, on_the_cpu()),
        ("still-b.mp4", 1.0, 5.0, muted.clone()),
        ("still.mkv", 1.0, 5.0, muted.clone()),
        ("still.ts", 1.0, 5.0, muted.clone()),
        ("still.flv", 1.0, 5.0, muted),
        ("silent.mp4", 1.0, 5.0, on_the_cpu()),
        ("slow.mp4", 3.5, 8.9, on_the_cpu()),
        ("late-picture.mp4", 1.0, 9.0, on_the_cpu()),
        ("late-picture.mkv", 1.0, 9.0, on_the_cpu()),
        ("late-picture.ts", 1.0, 9.0, on_the_cpu()),
        ("cut.mp4", 0.2, 3.0, on_the_cpu()),
        ("cut.mp4", 1.0, 3.0, on_the_cpu()),
    ] {
        let what = format!("{name} {start} to {end}, {:?}", options.audio);
        // A copy, since Replace takes it away.
        let input = at("in").join(name);
        std::fs::create_dir_all(at("in")).unwrap();
        std::fs::copy(at(name), &input).unwrap();
        let job = JobSpec { replace_original: true, trim: Some(Trim { start, end }), ..spec(&input, options) };
        let (_, done) = b.engine.submit_and_wait(job);
        let result = done.await.unwrap().unwrap_or_else(|e| panic!("{what}: {e}"));
        assert_eq!((result.short_of, result.stopped), (None, None), "{what}");
        assert!(result.replaced_original, "{what}: Replace works");
        std::fs::remove_file(&result.output).unwrap();
    }
}

/// On a clip of a few frames FFmpeg's own count of the time written can end at
/// zero: with SVT-AV1 on one frame, with NVENC on three.
#[tokio::test(flavor = "multi_thread")]
async fn a_clip_of_a_few_frames_is_saved() {
    let Some(b) = bench().await else { return };
    let report = b.engine.hardware(false).await.unwrap();
    for frames in [1, 3] {
        let input = b.root.join(format!("blink{frames}.mp4"));
        let mut cmd = b.tools.ffmpeg();
        cmd.args(["-y", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc2=s=320x180:r=30", "-frames:v"]).args([
            &frames.to_string(),
            "-c:v",
            "libx264",
        ]);
        let out = ffmpeg::run(cmd.arg(&input), Duration::from_secs(60)).await.unwrap();
        assert!(out.ok, "{}", out.stderr);
        for name in ["libx264", "libsvtav1", "h264_nvenc"] {
            let encoder = encoders::find(name).unwrap();
            if !report.works(name) {
                continue;
            }
            let options =
                EncodeOptions { codec: encoder.codec, encoder: Some(name.into()), ..EncodeOptions::default() };
            let (_, done) = b.engine.submit_and_wait(spec(&input, options));
            let result = done.await.unwrap().unwrap_or_else(|e| panic!("{name}, {frames} frames: {e}"));
            assert_eq!(result.short_of, None, "{name}, {frames} frames");
        }
    }
}

/// Few frames a second: FFmpeg's own count of the time written runs seconds
/// behind there, and isn't taken for a short result.
#[tokio::test(flavor = "multi_thread")]
async fn a_slow_clip_is_not_taken_for_a_short_one() {
    let Some(b) = bench().await else { return };
    let input = b.root.join("slow.mp4");
    let mut cmd = b.tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc2=s=320x180:r=1:d=12", "-c:v", "libx264"]);
    let out = ffmpeg::run(cmd.arg(&input), Duration::from_secs(60)).await.unwrap();
    assert!(out.ok, "{}", out.stderr);
    let (_, done) = b.engine.submit_and_wait(spec(&input, EncodeOptions::default()));
    let result = done.await.unwrap().unwrap();
    assert_eq!((result.short_of, result.duration), (None, 12.0));
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn a_read_only_results_folder_says_what_to_do() {
    use std::os::unix::fs::PermissionsExt;
    let Some(b) = bench().await else { return };
    let input = b.root.join("clip.mp4");
    make_source(&b.tools, &input, 3, "640x360").await;
    let locked = b.root.join("locked");
    std::fs::create_dir(&locked).unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o555)).unwrap();
    if std::fs::write(locked.join("probe"), b"").is_ok() {
        eprintln!("skipped: running as a user who can write anywhere (root)");
        return;
    }

    let job = JobSpec { output_dir: Some(locked.clone()), ..spec(&input, EncodeOptions::default()) };
    let (_, done) = b.engine.submit_and_wait(job);
    let Failure { message: error, passes } = done.await.unwrap().unwrap_err();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(error.starts_with("Sub20 isn't allowed to save in"), "{error}");
    assert!(passes, "{error}");
    assert!(error.contains("Choose another folder for results in Settings"), "{error}");
}

/// Average saturation of a video, from FFmpeg's signalstats (0–~180).
async fn saturation(tools: &Tools, path: &Path, filter: &str) -> f64 {
    let mut cmd = tools.ffmpeg();
    let chain = if filter.is_empty() {
        "signalstats,metadata=print:file=-".to_string()
    } else {
        format!("{filter},signalstats,metadata=print:file=-")
    };
    cmd.args(["-loglevel", "error", "-i"]).arg(path).args(["-vf", &chain, "-f", "null", "-"]);
    let out = ffmpeg::run(&mut cmd, Duration::from_secs(120)).await.unwrap();
    let values: Vec<f64> = out
        .stdout
        .lines()
        .filter_map(|l| l.strip_prefix("lavfi.signalstats.SATAVG="))
        .filter_map(|v| v.trim().parse().ok())
        .collect();
    values.iter().sum::<f64>() / values.len().max(1) as f64
}

#[tokio::test(flavor = "multi_thread")]
async fn an_hdr_clip_comes_out_in_ordinary_colour() {
    let Some(b) = bench().await else { return };
    let report = b.engine.hardware(false).await.unwrap();
    if !report.tone_map || !report.works("libx265") {
        skip("this FFmpeg lacks zscale or libx265");
        return;
    }
    // A real HDR10 file: the test pattern converted to PQ and BT.2020, 10-bit
    // HEVC, tagged the way a phone or console tags it.
    let input = b.root.join("hdr.mp4");
    let mut cmd = b.tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc2=s=1280x720:r=30:d=3"])
        .args(["-vf", "zscale=tin=bt709:t=smpte2084:pin=bt709:p=bt2020:min=bt709:m=bt2020nc:rin=tv:r=tv:npl=100,format=yuv420p10le"])
        .args(["-c:v", "libx265", "-crf", "16", "-x265-params", "log-level=error:hdr10=1"])
        .args(["-color_primaries", "bt2020", "-color_trc", "smpte2084", "-colorspace", "bt2020nc"])
        .arg(&input);
    let out = ffmpeg::run(&mut cmd, Duration::from_secs(120)).await.unwrap();
    assert!(out.ok, "could not make the HDR clip: {}", out.stderr);
    let info = probe::probe(&b.tools, &input).await.unwrap();
    assert_eq!(info.hdr, Some(sub20_core::probe::Hdr::Pq));

    let options = EncodeOptions { target_mb: 3.0, encoder: Some("libx264".into()), ..EncodeOptions::default() };
    let (_, done) = b.engine.submit_and_wait(spec(&input, options));
    let result = done.await.unwrap().expect("the HDR clip should compress");

    let mut cmd = b.tools.ffprobe();
    cmd.args([
        "-v",
        "error",
        "-select_streams",
        "v:0",
        "-show_entries",
        "stream=color_transfer,color_primaries,pix_fmt",
    ])
    .args(["-of", "csv=p=0"])
    .arg(&result.output);
    let tags = ffmpeg::run(&mut cmd, Duration::from_secs(30)).await.unwrap().stdout;
    assert_eq!(tags.trim().trim_end_matches(','), "yuv420p,bt709,bt709", "the result is tagged as ordinary colour");

    // Played as if it were ordinary video, HDR looks grey: little colour.
    let grey = saturation(&b.tools, &input, "format=yuv420p").await;
    let made = saturation(&b.tools, &result.output, "").await;
    assert!(made > grey * 2.5, "the result should have its colour back: saturation {made:.0}, untreated {grey:.0}");
    assert!(b
        .events
        .all()
        .iter()
        .any(|e| matches!(e, JobEvent::Log { line, .. } if line.contains("converted to ordinary colour"))));
}

/// How bright each quarter of the first frame is, top-left first then
/// clockwise, as a player shows it (FFmpeg applies a display matrix when it
/// decodes, as players do).
async fn quarters(tools: &Tools, path: &Path) -> [f64; 4] {
    let mut out = [0.0; 4];
    for (i, (x, y)) in [("0", "0"), ("iw/2", "0"), ("iw/2", "ih/2"), ("0", "ih/2")].into_iter().enumerate() {
        let mut cmd = tools.ffmpeg();
        cmd.args(["-loglevel", "error", "-i"])
            .arg(path)
            .args(["-frames:v", "1", "-vf"])
            .arg(format!("crop=iw/2:ih/2:{x}:{y},signalstats,metadata=print:file=-"))
            .args(["-f", "null", "-"]);
        let run = ffmpeg::run(&mut cmd, Duration::from_secs(60)).await.unwrap();
        out[i] = run
            .stdout
            .lines()
            .find_map(|l| l.strip_prefix("lavfi.signalstats.YAVG="))
            .and_then(|v| v.trim().parse().ok())
            .unwrap();
    }
    out
}

/// Which quarter is the bright one.
fn bright(quarters: [f64; 4]) -> usize {
    (0..4).max_by(|&a, &b| quarters[a].total_cmp(&quarters[b])).unwrap()
}

/// A landscape recording with a white block in its top-left quarter, turned
/// by a display matrix the way a phone held upright tags it. `then` is more
/// filters after the block, `encode` the video codec's arguments; the
/// rotation is put on with a stream copy.
async fn make_turned(tools: &Tools, dir: &Path, name: &str, then: &str, encode: &[&str]) -> PathBuf {
    let plain = dir.join(format!("plain-{name}"));
    let mut cmd = tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-f", "lavfi", "-i", "color=c=black:s=1280x720:r=30:d=3"])
        .args(["-f", "lavfi", "-i", "sine=frequency=440:duration=3"])
        .arg("-vf")
        .arg(format!("drawbox=x=0:y=0:w=640:h=360:color=white:t=fill{then}"))
        .args(encode)
        .args(["-c:a", "aac", "-shortest"])
        .arg(&plain);
    let out = ffmpeg::run(&mut cmd, Duration::from_secs(120)).await.unwrap();
    assert!(out.ok, "could not make the clip: {}", out.stderr);
    let turned = dir.join(name);
    let mut cmd = tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-display_rotation", "90", "-i"])
        .arg(&plain)
        .args(["-c", "copy"])
        .arg(&turned);
    let out = ffmpeg::run(&mut cmd, Duration::from_secs(60)).await.unwrap();
    assert!(out.ok, "could not turn the clip: {}", out.stderr);
    turned
}

/// The result stands the way the source is shown: portrait, with the white
/// block in the same corner, and no display matrix left to turn it again.
async fn stands_like_its_source(tools: &Tools, source: &Path, result: &Path) {
    let shown = probe::probe(tools, source).await.unwrap();
    let made = probe::probe(tools, result).await.unwrap();
    assert!(shown.display_height > shown.display_width, "the source is shown upright: {shown:?}");
    assert!(made.display_height > made.display_width, "the result is portrait too: {made:?}");
    assert_eq!(made.rotation, 0, "the picture itself is turned, so nothing turns it twice");
    let (want, got) = (quarters(tools, source).await, quarters(tools, result).await);
    assert_eq!(bright(got), bright(want), "the white block is in the same corner: source {want:?}, result {got:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_clip_turned_by_a_display_matrix_comes_out_upright() {
    let Some(b) = bench().await else { return };
    let input = make_turned(&b.tools, &b.root, "phone.mp4", "", &["-c:v", "libx264", "-preset", "ultrafast"]).await;
    let info = probe::probe(&b.tools, &input).await.unwrap();
    assert!(info.rotation == 90 || info.rotation == 270, "the clip carries a quarter turn: {info:?}");

    // Scaled, as a real phone clip nearly always is: the planner's size must
    // come from the shown picture, or a portrait clip comes out squashed.
    let options = EncodeOptions {
        target_mb: 2.0,
        encoder: Some("libx264".into()),
        auto_resolution: false,
        max_short_side: Some(480),
        ..EncodeOptions::default()
    };
    let (_, done) = b.engine.submit_and_wait(spec(&input, options));
    let result = done.await.unwrap().expect("the turned clip should compress");
    assert!(result.size_bytes <= 2 * MB);
    assert!(result.width == 480 && result.height > 800, "scaled, still portrait: {}x{}", result.width, result.height);
    stands_like_its_source(&b.tools, &input, &result.output).await;
}

/// When the brightest frame of a file is shown, in seconds.
async fn brightest_at(tools: &Tools, path: &Path) -> f64 {
    let mut cmd = tools.ffmpeg();
    cmd.args(["-loglevel", "error", "-i"]).arg(path).args([
        "-an",
        "-vf",
        "signalstats,metadata=print:file=-",
        "-f",
        "null",
        "-",
    ]);
    let out = ffmpeg::run(&mut cmd, Duration::from_secs(120)).await.unwrap().stdout;
    let (mut at, mut best) = (f64::NAN, (f64::NAN, f64::MIN));
    for line in out.lines() {
        if let Some(time) = line.split_whitespace().find_map(|w| w.strip_prefix("pts_time:")) {
            at = time.parse().unwrap_or(f64::NAN);
        } else if let Some(y) = line.strip_prefix("lavfi.signalstats.YAVG=").and_then(|v| v.trim().parse::<f64>().ok())
        {
            if y > best.1 {
                best = (at, y);
            }
        }
    }
    best.0
}

/// Each stream's own length in a file.
async fn stream_lengths(tools: &Tools, path: &Path) -> Vec<(String, f64)> {
    let mut cmd = tools.ffprobe();
    cmd.args(["-v", "error", "-show_entries", "stream=codec_type,duration", "-of", "csv=p=0"]).arg(path);
    let out = ffmpeg::run(&mut cmd, Duration::from_secs(30)).await.unwrap().stdout;
    out.lines()
        .filter_map(|l| {
            let (kind, seconds) = l.trim().split_once(',')?;
            Some((kind.to_string(), seconds.parse().ok()?))
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_variable_frame_rate_clip_fits_and_its_sound_ends_with_the_picture() {
    let Some(b) = bench().await else { return };
    // A phone's variable frame rate: 60 fps for two seconds, then frames
    // kept unevenly (two in three, then one in four), timestamps as they were.
    // A white frame at 5 s marks the time: a frame rate spread evenly over the
    // clip would move it to about 6.7 s.
    let input = b.root.join("android.mp4");
    let mut cmd = b.tools.ffmpeg();
    cmd.args(["-y", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc2=s=1280x720:r=60:d=8"])
        .args(["-f", "lavfi", "-i", "sine=frequency=440:duration=8"])
        .args([
            "-vf",
            "drawbox=c=white:t=fill:enable='between(t\\,5\\,5.01)',select='lt(n\\,120)+between(n\\,120\\,299)*not(eq(mod(n\\,3)\\,2))+gte(n\\,300)*not(mod(n\\,4))'",
        ])
        .args(["-fps_mode", "vfr", "-c:v", "libx264", "-preset", "ultrafast", "-crf", "20"])
        .args(["-c:a", "aac", "-shortest"])
        .arg(&input);
    let out = ffmpeg::run(&mut cmd, Duration::from_secs(120)).await.unwrap();
    assert!(out.ok, "could not make the clip: {}", out.stderr);
    let mut cmd = b.tools.ffprobe();
    cmd.args([
        "-v",
        "error",
        "-select_streams",
        "v:0",
        "-show_entries",
        "stream=r_frame_rate,avg_frame_rate",
        "-of",
        "csv=p=0",
    ])
    .arg(&input);
    let rates = ffmpeg::run(&mut cmd, Duration::from_secs(30)).await.unwrap().stdout;
    let (r, avg) = rates.trim().split_once(',').unwrap();
    assert_ne!(r, avg, "the clip's frame rate varies");

    let options = EncodeOptions { target_mb: 1.0, encoder: Some("libx264".into()), ..EncodeOptions::default() };
    let (_, done) = b.engine.submit_and_wait(spec(&input, options));
    let result = done.await.unwrap().expect("the variable-rate clip should compress");
    assert!(result.size_bytes <= MB, "{} bytes is over the limit", result.size_bytes);

    let of = |lengths: &[(String, f64)], kind: &str| lengths.iter().find(|(k, _)| k == kind).map(|(_, s)| *s).unwrap();
    let (source, made) = (stream_lengths(&b.tools, &input).await, stream_lengths(&b.tools, &result.output).await);
    let (video, audio) = (of(&made, "video"), of(&made, "audio"));
    assert!(
        (video - of(&source, "video")).abs() < 0.25,
        "the picture lasts as long as the source's: {source:?}, {made:?}"
    );
    assert!((video - audio).abs() < 0.15, "sound and picture end together: {made:?}");
    let (was, is) = (brightest_at(&b.tools, &input).await, brightest_at(&b.tools, &result.output).await);
    assert!((was - 5.0).abs() < 0.02, "the source's white frame is at 5 s: {was}");
    assert!((is - was).abs() < 0.1, "the white frame stays at 5 s, with the sound: {is}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_turned_ten_bit_hlg_clip_comes_out_upright_in_ordinary_colour() {
    let Some(b) = bench().await else { return };
    let report = b.engine.hardware(false).await.unwrap();
    if !report.tone_map || !report.works("libx265") {
        skip("this FFmpeg lacks zscale or libx265");
        return;
    }
    // An iPhone's kind: 10-bit HEVC in hybrid log-gamma, held upright.
    let to_hlg =
        ",zscale=tin=bt709:t=arib-std-b67:pin=bt709:p=bt2020:min=bt709:m=bt2020nc:rin=tv:r=tv,format=yuv420p10le";
    let hlg = [
        "-c:v",
        "libx265",
        "-crf",
        "18",
        "-x265-params",
        "log-level=error",
        "-tag:v",
        "hvc1",
        "-color_primaries",
        "bt2020",
        "-color_trc",
        "arib-std-b67",
        "-colorspace",
        "bt2020nc",
    ];
    let input = make_turned(&b.tools, &b.root, "iphone.mov", to_hlg, &hlg).await;
    let info = probe::probe(&b.tools, &input).await.unwrap();
    assert_eq!(info.hdr, Some(sub20_core::probe::Hdr::Hlg), "{info:?}");
    assert!(info.rotation == 90 || info.rotation == 270, "{info:?}");

    let options = EncodeOptions { target_mb: 2.0, encoder: Some("libx264".into()), ..EncodeOptions::default() };
    let (_, done) = b.engine.submit_and_wait(spec(&input, options));
    let result = done.await.unwrap().expect("the HLG clip should compress");
    assert!(result.size_bytes <= 2 * MB);
    let mut cmd = b.tools.ffprobe();
    cmd.args([
        "-v",
        "error",
        "-select_streams",
        "v:0",
        "-show_entries",
        "stream=color_transfer,color_primaries,pix_fmt",
    ])
    .args(["-of", "csv=p=0"])
    .arg(&result.output);
    let tags = ffmpeg::run(&mut cmd, Duration::from_secs(30)).await.unwrap().stdout;
    assert_eq!(tags.trim().trim_end_matches(','), "yuv420p,bt709,bt709", "the result is tagged as ordinary colour");
    assert!(b
        .events
        .all()
        .iter()
        .any(|e| matches!(e, JobEvent::Log { line, .. } if line.contains("converted to ordinary colour"))));
    stands_like_its_source(&b.tools, &input, &result.output).await;
}
