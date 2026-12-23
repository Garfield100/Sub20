//! Compresses videos from the command line with the same engine the app
//! uses, and prints what happened. Handy for trying real clips.
//!
//! cargo run -p sub20-core --example compress -- [--mb 20] [--encoder NAME] [--short-side N] [--trim START END] [--out DIR] [--json] FILE...
//!
//! `--short-side` turns automatic resolution off and caps the picture's short side.
//! `--trim` keeps that part of every file, in seconds.
//! `--json` prints one line of JSON per file instead (the source as the engine
//! probed it, and the result or the error), for `scripts/record-clips.mts`.

use std::path::PathBuf;
use std::sync::Arc;

use sub20_core::job::{EncodeOptions, JobEvent, JobSpec, Origin, Trim};
use sub20_core::Engine;

#[tokio::main]
async fn main() {
    let mut options = EncodeOptions::default();
    let mut out: Option<PathBuf> = None;
    let mut files = Vec::new();
    let mut json = false;
    let mut trim = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--mb" => options.target_mb = args.next().and_then(|v| v.parse().ok()).expect("--mb needs a number"),
            "--encoder" => {
                options.encoder = args.next();
                // Plan for the encoder's codec, as the window does when it is picked.
                if let Some(encoder) = options.encoder.as_deref().and_then(sub20_core::encoders::find) {
                    options.codec = encoder.codec;
                }
            }
            "--short-side" => {
                options.auto_resolution = false;
                options.max_short_side =
                    Some(args.next().and_then(|v| v.parse().ok()).expect("--short-side needs a number"));
            }
            "--trim" => {
                let mut seconds = || args.next().and_then(|v| v.parse().ok()).expect("--trim needs a start and an end");
                trim = Some(Trim { start: seconds(), end: seconds() });
            }
            "--out" => out = args.next().map(PathBuf::from),
            "--json" => json = true,
            _ => files.push(PathBuf::from(arg)),
        }
    }
    if files.is_empty() {
        eprintln!("usage: compress [--mb 20] [--encoder NAME] [--short-side N] [--trim START END] [--out DIR] [--json] FILE...");
        std::process::exit(2);
    }

    let scratch = std::env::temp_dir().join("sub20-example");
    let engine = Engine::new(
        &scratch.join("data"),
        &scratch.join("work"),
        Vec::new(),
        Arc::new(move |event: JobEvent| match event {
            _ if json => {}
            JobEvent::Started { encoder, video_kbps, width, height, .. } => {
                println!("  started: {encoder}, {width}x{height}, {video_kbps} kbps")
            }
            JobEvent::Retry { .. } | JobEvent::Fallback { .. } => println!("  {event:?}"),
            JobEvent::Log { line, .. } if !line.starts_with('"') && !line.contains("ffmpeg") => {
                println!("  note: {line}")
            }
            _ => {}
        }),
    );
    // History off: trying clips shouldn't fill the app's history.
    engine.settings().update(|s| s.history_enabled = false).expect("settings");

    for file in files {
        let source = if json { engine.probe(&file).await.ok() } else { None };
        if !json {
            println!("{}", file.display());
        }
        let file_shown = file.display().to_string();
        let spec = JobSpec {
            input: file,
            trim,
            options: options.clone(),
            output_dir: out.clone(),
            origin: Origin::Manual,
            output_name: None,
            replace_original: false,
        };
        let (_, done) = engine.submit_and_wait(spec);
        let outcome = done.await.expect("engine stopped");
        if json {
            let (result, error) = match outcome {
                Ok(r) => (Some(r), None),
                Err(e) => (None, Some(e.to_string())),
            };
            let line = serde_json::json!({
                "file": file_shown, "targetMb": options.target_mb, "source": source, "result": result, "error": error,
            });
            println!("{line}");
            continue;
        }
        match outcome {
            Ok(r) => println!(
                "  done: {:.2} MB of {:.0} MB ({:.1}% of the limit), {}x{}, {} kbps, {} in {:.1}s, {} attempt(s){}{}",
                r.size_bytes as f64 / 1048576.0,
                r.original_bytes as f64 / 1048576.0,
                r.size_bytes as f64 / (options.target_mb * 1048576.0) * 100.0,
                r.width,
                r.height,
                r.video_kbps,
                r.encoder,
                r.elapsed_seconds,
                r.attempts,
                r.fell_back_from.map(|f| format!(", fell back from {f}")).unwrap_or_default(),
                r.short_of
                    .map(|s| format!(", short: {:.2}s of {s:.2}s, {:?}", r.duration, r.stopped))
                    .unwrap_or_default(),
            ),
            Err(error) => println!("  failed: {error}"),
        }
    }
}
