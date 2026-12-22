//! Times what the engine does against FFmpeg alone (P1-T2): the encoder test
//! the app runs at startup, and one compress per working encoder, through
//! the engine and as a plain FFmpeg run of the same first-attempt command.
//! The difference is the engine's own cost (probing, planning, retries,
//! reading progress, saving the result).
//!
//! node scripts/cargo.mjs run --release -p sub20-core --example perf -- [--mb 20] [--runs 3] [--first-try] [--encoder NAME]... FILE
//!
//! `--first-try` skips the engine's jobs and prints the plain run's size,
//! the size of the engine's first attempt (`plan::first_aim`, `plan::source_cap`), as
//! a share of the target. `--encoder` measures only the encoders named.
//!
//! Its settings, history and results stay in a scratch folder of its own;
//! the app's are never read.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use sub20_core::command::{self, EncodeArgs, Pass};
use sub20_core::encoders;
use sub20_core::ffmpeg::Tools;
use sub20_core::hardware::{self, State};
use sub20_core::job::{EncodeOptions, JobEvent, JobSpec, Origin};
use sub20_core::{plan, probe, Engine};

#[tokio::main]
async fn main() {
    let mut options = EncodeOptions::default();
    let mut runs = 3;
    let mut first_try = false;
    let mut only: Vec<String> = Vec::new();
    let mut file = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--mb" => options.target_mb = args.next().and_then(|v| v.parse().ok()).expect("--mb needs a number"),
            "--runs" => runs = args.next().and_then(|v| v.parse().ok()).expect("--runs needs a number"),
            "--first-try" => first_try = true,
            "--encoder" => only.push(args.next().expect("--encoder needs a name")),
            _ => file = Some(PathBuf::from(arg)),
        }
    }
    let Some(file) = file else {
        eprintln!("usage: perf [--mb 20] [--runs 3] [--first-try] [--encoder NAME]... FILE");
        std::process::exit(2);
    };

    let scratch = std::env::temp_dir().join("sub20-perf");
    let out = scratch.join("out");
    let _ = std::fs::remove_dir_all(&scratch);
    std::fs::create_dir_all(&out).expect("scratch folder");
    let tools = Tools::locate(None, &[]).expect("FFmpeg on PATH");
    println!("ffmpeg: {}", tools.ffmpeg.display());

    // The encoder test, as the window asks for it after launch.
    let mut report = None;
    for run in 1..=runs {
        let began = Instant::now();
        let found = hardware::detect(&tools).await;
        println!("detect run {run}: {:.2}s", began.elapsed().as_secs_f64());
        report = Some(found);
    }
    let report = report.expect("at least one run");
    let working: Vec<&str> =
        report.encoders.iter().filter(|e| e.state == State::Works).map(|e| e.name.as_str()).collect();
    println!("working: {}", working.join(", "));

    // Retries and fallbacks, said after each job's line.
    let said: Arc<Mutex<Vec<String>>> = Arc::default();
    let heard = said.clone();
    let engine = Engine::new(
        &scratch.join("data"),
        &scratch.join("work"),
        Vec::new(),
        Arc::new(move |event: JobEvent| match event {
            JobEvent::Retry { attempt, over_percent, video_kbps, .. } => {
                heard.lock().unwrap().push(format!("retry {attempt}: {over_percent:.1}% over, now {video_kbps} kbps"))
            }
            JobEvent::Fallback { from, to, reason, .. } => {
                heard.lock().unwrap().push(format!("fallback {from} -> {to}: {reason}"))
            }
            _ => {}
        }),
    );
    engine.settings().update(|s| s.history_enabled = false).expect("settings");
    // The app tests the encoders at startup, so its first job doesn't wait
    // for them; warm this engine the same way before timing it.
    if !first_try {
        engine.hardware(false).await.expect("encoder test");
    }
    let info = probe::probe(&tools, &file).await.expect("probe");
    println!(
        "clip: {}x{} {:.1} fps, {:.1}s, {:.1} MB, target {} MB",
        info.width,
        info.height,
        info.fps.unwrap_or(0.0),
        info.duration,
        info.size_bytes as f64 / 1048576.0,
        options.target_mb
    );
    if !first_try {
        println!("encoder | planned | plain FFmpeg s | engine s | engine attempts | MB | finished on");
    }

    for name in working {
        // libaom-av1 is never automatic and takes minutes; leave it out.
        if name == "libaom-av1" || !(only.is_empty() || only.iter().any(|o| o == name)) {
            continue;
        }
        let encoder = encoders::find(name).expect("catalog");
        let mut opts = options.clone();
        opts.codec = encoder.codec;
        opts.encoder = Some(name.to_string());
        let planned = plan::plan(&info, None, &opts).expect("plan");
        let planned_at = format!("{}x{} {} kbps", planned.width, planned.height, planned.video_kbps);
        let plain_out = out.join(format!("plain-{name}.{}", command::extension(&planned, &opts)));
        let argv = command::build(&EncodeArgs {
            input: &file,
            output: &plain_out,
            info: &info,
            plan: &planned,
            options: &opts,
            encoder,
            device: report.device(name),
            video_kbps: plan::first_aim(name, planned.video_kbps)
                .min(plan::source_cap(encoder, &info, &planned).unwrap_or(u32::MAX)),
            hardware_decode: opts.hardware_decode,
            pass: Pass::Single,
            tone_map: info.hdr.is_some() && report.tone_map,
        });
        let plain = time_ffmpeg(&tools, &argv, &scratch).await;
        if first_try && plain.starts_with("failed") {
            println!("first try | {name} | {planned_at} | {plain}");
            continue;
        }
        if first_try {
            let bytes = std::fs::metadata(&plain_out).map(|m| m.len()).unwrap_or(0);
            let share = bytes as f64 / (options.target_mb * 1048576.0) * 100.0;
            println!("first try | {name} | {planned_at} | {plain} s | {bytes} bytes | {share:.1}% of the target");
            continue;
        }

        let (_, done) = engine.submit_and_wait(JobSpec {
            input: file.clone(),
            trim: None,
            options: opts,
            output_dir: Some(out.clone()),
            origin: Origin::Manual,
            output_name: Some(format!("engine-{name}")),
            replace_original: false,
        });
        match done.await.expect("engine stopped") {
            Ok(r) => println!(
                "{name} | {planned_at} | {plain} | {:.2} | {} | {:.2} | {}",
                r.elapsed_seconds,
                r.attempts,
                r.size_bytes as f64 / 1048576.0,
                r.encoder
            ),
            Err(error) => println!("{name} | {planned_at} | {plain} | failed: {error} | | | "),
        }
        for line in said.lock().unwrap().drain(..) {
            println!("    {line}");
        }
    }
    let _ = std::fs::remove_dir_all(&scratch);
}

/// Runs FFmpeg with `argv` as the engine would, and returns its time, or why it failed.
async fn time_ffmpeg(tools: &Tools, argv: &[std::ffi::OsString], cwd: &Path) -> String {
    let mut cmd = tools.ffmpeg();
    cmd.args(argv).current_dir(cwd);
    let began = Instant::now();
    match sub20_core::ffmpeg::run(&mut cmd, std::time::Duration::from_secs(3600)).await {
        Ok(out) if out.ok => format!("{:.2}", began.elapsed().as_secs_f64()),
        Ok(out) => format!("failed: {}", sub20_core::ffmpeg::tail(&out.stderr, 1)),
        Err(e) => format!("failed: {e}"),
    }
}
