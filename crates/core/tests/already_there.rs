//! What happens to originals in a watched folder, through real FFmpeg encodes
//! with "Delete them". Skipped (with a note) without FFmpeg, as `e2e.rs` is.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, Once, OnceLock};
use std::time::{Duration, Instant};

use sub20_core::ffmpeg::{self, Tools};
use sub20_core::job::JobEvent;
use sub20_core::settings::{Existing, Originals};
use sub20_core::watch::{WatchStatus, Watcher};
use sub20_core::Engine;

struct Watched {
    inbox: PathBuf,
    engine: Engine,
    watcher: Watcher,
    binned: Arc<Mutex<Vec<PathBuf>>>,
    _dir: tempfile::TempDir,
}

/// A watched folder with `old` clips in it, after its first scan. `on_start`
/// runs once, when the first encode starts.
async fn watched(old: usize, on_start: fn(&Engine, &Path)) -> Option<Watched> {
    let Ok(tools) = Tools::locate(None, &[]) else {
        assert!(std::env::var_os("SUB20_E2E_STRICT").is_none(), "FFmpeg is not installed");
        eprintln!("skipped: FFmpeg is not installed");
        return None;
    };
    let dir = tempfile::tempdir().unwrap();
    let inbox = dir.path().join("inbox");
    std::fs::create_dir_all(&inbox).unwrap();
    let clip = dir.path().join("clip.mp4");
    let mut cmd = tools.ffmpeg();
    cmd.args(["-loglevel", "error", "-f", "lavfi", "-i", "testsrc2=s=320x180:r=30:d=1", "-c:v", "libx264"]).arg(&clip);
    let made = ffmpeg::run(&mut cmd, Duration::from_secs(60)).await.unwrap();
    assert!(made.ok, "{}", made.stderr);
    for n in 1..=old {
        std::fs::copy(&clip, inbox.join(format!("old{n}.mp4"))).unwrap();
    }

    // A bin of the test's own, never the system's.
    let binned: Arc<Mutex<Vec<PathBuf>>> = Arc::default();
    let bin = binned.clone();
    let to_bin = move |file: &Path| {
        bin.lock().unwrap().push(file.to_path_buf());
        std::fs::remove_file(file)
    };
    let (this, once, folder) = (Arc::new(OnceLock::<Engine>::new()), Once::new(), inbox.clone());
    let known = this.clone();
    let sink = move |event: JobEvent| {
        if let (JobEvent::Started { .. }, Some(engine)) = (&event, known.get()) {
            once.call_once(|| on_start(engine, &folder));
        }
    };
    let data = dir.path().join("data");
    let engine = Engine::with_bin(&data, &dir.path().join("work"), Vec::new(), Arc::new(sink), Box::new(to_bin));
    let _ = this.set(engine.clone());
    engine
        .settings()
        .update(|s| {
            s.watch.enabled = true;
            s.watch.folder = Some(inbox.clone());
            s.watch.compress = true;
            s.watch.originals = Originals::Delete;
            s.watch.stable_seconds = 1;
            s.watch.poll_seconds = 1;
        })
        .unwrap();
    let watcher = Watcher::new(engine.clone(), &data, Arc::new(|_| {}));
    watcher.reload();
    let watched = Watched { inbox, engine, watcher, binned, _dir: dir };
    watched.until("the first scan", |s| s.last_scan != 0).await;
    Some(watched)
}

impl Watched {
    async fn until(&self, what: &str, wanted: impl Fn(&WatchStatus) -> bool) {
        let deadline = Instant::now() + Duration::from_secs(120);
        while !wanted(&self.watcher.status()) {
            assert!(Instant::now() < deadline, "{what} didn't happen in 120 s: {:?}", self.watcher.status());
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    /// The question about the `old` clips.
    async fn asked(&self, old: u32) {
        self.engine.settings().update(|s| s.watch.existing = Existing::ProcessExisting).unwrap();
        self.watcher.reload();
        self.until("the question", |s| s.waiting == old).await;
    }

    fn binned(&self) -> Vec<PathBuf> {
        let mut binned = self.binned.lock().unwrap().clone();
        binned.sort();
        binned
    }

    fn done(&self) {
        self.engine.settings().update(|s| s.watch.enabled = false).unwrap();
        self.watcher.reload();
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn originals_already_there_go_to_the_bin_only_after_a_yes() {
    let Some(w) = watched(6, |_, _| {}).await else { return };
    w.asked(6).await;
    tokio::time::sleep(Duration::from_secs(5)).await; // Several scans.
    let status = w.watcher.status();
    assert_eq!((status.waiting, status.in_progress, status.done), (6, 0, 0), "{status:?}");
    assert!(w.binned().is_empty(), "an original went before the answer");

    w.watcher.decide(true);
    w.until("every clip compressed", |s| (s.done, s.failed, s.in_progress) == (6, 0, 0)).await;
    tokio::time::sleep(Duration::from_secs(5)).await;
    assert_eq!(w.watcher.status().done, 6, "none twice");
    assert_eq!(w.binned(), (1..=6).map(|n| w.inbox.join(format!("old{n}.mp4"))).collect::<Vec<_>>());
    assert_eq!(std::fs::read_dir(&w.inbox).unwrap().count(), 6, "a result for each");
    w.done();
}

#[tokio::test(flavor = "multi_thread")]
async fn originals_are_kept_once_the_setting_says_so() {
    let keep = |engine: &Engine, _: &Path| {
        engine.settings().update(|s| s.watch.originals = Originals::Keep).unwrap();
    };
    let Some(w) = watched(4, keep).await else { return };
    w.asked(4).await;
    w.watcher.decide(true);
    w.until("every clip compressed", |s| (s.done, s.failed, s.in_progress) == (4, 0, 0)).await;
    assert_eq!(w.binned(), <[PathBuf; 0]>::default(), "kept, though they were in line before");

    // Chosen again, it counts for a new clip.
    w.engine.settings().update(|s| s.watch.originals = Originals::Delete).unwrap();
    w.watcher.reload();
    std::fs::copy(w.inbox.join("old1.mp4"), w.inbox.join("new.mp4")).unwrap();
    w.until("the new clip compressed", |s| (s.done, s.failed) == (5, 0)).await;
    assert_eq!(w.binned(), [w.inbox.join("new.mp4")]);
    w.done();
}

#[tokio::test(flavor = "multi_thread")]
async fn an_original_that_grew_meanwhile_stays_until_all_of_it_is_compressed() {
    let grow = |_: &Engine, inbox: &Path| {
        let mut file = std::fs::OpenOptions::new().append(true).open(inbox.join("old1.mp4")).unwrap();
        file.write_all(b"\0\0\0\x10free        ").unwrap();
    };
    let Some(w) = watched(1, grow).await else { return };
    w.asked(1).await;
    w.watcher.decide(true);
    w.until("the clip compressed", |s| s.done == 1).await;
    assert_eq!(w.binned(), <[PathBuf; 0]>::default(), "more was saved since");
    w.until("all of it compressed", |s| (s.done, s.failed) == (2, 0)).await;
    assert_eq!(w.binned(), [w.inbox.join("old1.mp4")]);
    w.done();
}
