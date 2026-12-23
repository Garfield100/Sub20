//! Folder watch: put whatever appears in a folder on the bench, or compress
//! it straight away (`WatchSettings::compress`).
//!
//! The folder is scanned on a timer rather than through OS notifications.
//! That is slower to react but behaves the same on network shares, synced
//! folders and every platform, and it makes "has this file finished
//! copying?" easy to answer: wait until it stops changing.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tokio::sync::watch;

use crate::engine::{looks_generated, Engine, Failure, CANCELED};
use crate::history;
use crate::job::{JobSpec, Origin};
use crate::settings::{write_atomic, Existing, Originals, OutputMode, WatchSettings};

/// File types the watch picks up.
pub const VIDEO_EXTENSIONS: &[&str] = &[
    "mp4", "mkv", "mov", "avi", "webm", "m4v", "wmv", "flv", "mpeg", "mpg", "ts", "m2ts", "3gp", "3g2", "mts", "mxf",
    "ogv", "vob",
];

pub fn is_video(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| VIDEO_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

/// A recording app's clip folder, offered so the watch can be pointed at it
/// in one click.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipFolder {
    /// The app that saves there, as people know it.
    pub app: String,
    pub path: PathBuf,
    /// Clips land in a subfolder per game.
    pub recursive: bool,
}

/// The clip folders of recording apps found at their default places in the
/// Videos folder. Windows only: that's where these apps run.
///
/// Steam isn't here: it keeps recordings as stream segments rather than video
/// files, and saves an exported clip wherever the player chooses.
pub fn clip_folders(videos: &Path) -> Vec<ClipFolder> {
    if cfg!(windows) {
        clip_folders_in(videos)
    } else {
        Vec::new()
    }
}

fn clip_folders_in(videos: &Path) -> Vec<ClipFolder> {
    [
        // The NVIDIA app: Instant Replay and recordings, one folder per game.
        ("NVIDIA app", "NVIDIA", true),
        // Xbox Game Bar (Win+Alt+R, Win+Alt+G).
        ("Xbox Game Bar", "Captures", false),
        // AMD Adrenalin's recorder, at the default its own page gives. Whether
        // it keeps a folder per game isn't confirmed; recursive is safe either way.
        ("AMD Adrenalin", "Radeon ReLive", true),
    ]
    .into_iter()
    .map(|(app, folder, recursive)| ClipFolder { app: app.into(), path: videos.join(folder), recursive })
    .filter(|found| found.path.is_dir())
    .collect()
}

/// Size and modification time: enough to tell whether a file changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Fingerprint {
    size: u64,
    modified: u64,
}

/// The file's own size and date, asked of the file itself: exact even while
/// another program is still writing it.
fn fingerprint(path: &Path) -> Option<Fingerprint> {
    print_of(&std::fs::metadata(path).ok()?)
}

fn print_of(meta: &std::fs::Metadata) -> Option<Fingerprint> {
    let modified = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs();
    Some(Fingerprint { size: meta.len(), modified })
}

/// A video found in the folder, with the size and date its directory listing
/// gave. Those come free with the listing on Windows, where asking the file
/// itself means opening it; but NTFS may not update them while a file is
/// still open for writing, so they only tell "unchanged since handled" and
/// anything else is asked of the file (`fingerprint`).
struct Found {
    path: PathBuf,
    listed: Option<Fingerprint>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Outcome {
    Done,
    Failed,
    /// Was already there when a "new files only" watch began.
    Skipped,
    /// Handed over to go on the bench.
    Benched,
}

/// What the watch hands to the shell.
#[derive(Clone, Debug, PartialEq)]
pub enum Arrival {
    /// Clips to put on the bench (the window's, or the saved one while there
    /// is no window).
    Bench(Vec<PathBuf>),
    /// This many clips to compress are held for the question about a pile
    /// ([`Watcher::decide`]), at launch or on resume. Said once per pile.
    Pile(u32),
}

/// Takes what the watch hands over (the shell).
pub type Hand = Arc<dyn Fn(Arrival) + Send + Sync>;

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Seen {
    print: Fingerprint,
    outcome: Outcome,
}

/// What the watch remembers between runs.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Memory {
    folder: Option<PathBuf>,
    /// The "what was already here" snapshot has been taken for `folder`.
    baselined: bool,
    files: HashMap<String, Seen>,
}

/// Shown in Settings.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchStatus {
    pub running: bool,
    pub folder: Option<PathBuf>,
    /// Unix time of the last scan.
    pub last_scan: u64,
    pub in_progress: u32,
    pub done: u32,
    pub failed: u32,
    /// Clips put on the bench since the app opened.
    pub benched: u32,
    /// Why the watch cannot run, when it cannot.
    pub problem: Option<String>,
    /// Clips that arrived while Sub20 was closed, held until the user says
    /// whether to compress them ([`Watcher::decide`]). Zero when none are held.
    pub waiting: u32,
    /// Paused for this session ([`Watcher::pause`]): set up, but not looking.
    pub paused: bool,
}

/// More clips than this arriving while Sub20 was closed are held for a
/// question at launch rather than all compressed at once.
pub const PILE: usize = 5;

struct Shared {
    engine: Engine,
    memory_path: PathBuf,
    memory: Mutex<Memory>,
    status: Mutex<WatchStatus>,
    in_flight: Mutex<HashSet<String>>,
    /// Clips whose job was canceled this session (Cancel all, a quit, an
    /// update), in the state they were in. Never saved, so the next start
    /// compresses them; left alone until then, so a Cancel all sticks. A
    /// resume counts as a start and clears it.
    canceled: Mutex<HashMap<String, Fingerprint>>,
    /// Clips that failed for a reason that passes (`Failure::passes`: a full
    /// disk, an absent drive), in the state they were in. Never saved, so the
    /// next start tries them again, as a reload does; left alone until then.
    stuck: Mutex<HashMap<String, Fingerprint>>,
    /// Reloads so far. A clip in line during one fails by the settings before
    /// it, so it is new again rather than `stuck`. Raised with `stuck` locked.
    reloads: AtomicU32,
    /// The pile held at launch (keys), while the question is open.
    held: Mutex<Option<HashSet<String>>>,
    hand: Hand,
}

/// Owns the background scan. Call [`Watcher::reload`] whenever the watch
/// settings change.
pub struct Watcher {
    shared: Arc<Shared>,
    stop: Mutex<Option<watch::Sender<bool>>>,
    /// No scan has run since Sub20 started, so what is new arrived while it
    /// was closed.
    launched: AtomicBool,
    /// Paused until [`Watcher::resume`] or the next start; never saved.
    paused: AtomicBool,
}

impl Watcher {
    pub fn new(engine: Engine, data_dir: &Path, hand: Hand) -> Watcher {
        let memory_path = data_dir.join("watch.json");
        let memory = crate::settings::read_json(&memory_path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        Watcher {
            shared: Arc::new(Shared {
                engine,
                memory_path,
                memory: Mutex::new(memory),
                status: Mutex::new(WatchStatus::default()),
                in_flight: Mutex::new(HashSet::new()),
                canceled: Mutex::new(HashMap::new()),
                stuck: Mutex::new(HashMap::new()),
                reloads: AtomicU32::new(0),
                held: Mutex::new(None),
                hand,
            }),
            stop: Mutex::new(None),
            launched: AtomicBool::new(true),
            paused: AtomicBool::new(false),
        }
    }

    /// Stops looking at the folder for this session. Clips already being
    /// compressed finish. Only a running watch pauses: one with a problem
    /// shows the problem, and would come back paused once it was fixed.
    pub fn pause(&self) {
        if !self.status().running {
            return;
        }
        self.paused.store(true, Ordering::SeqCst);
        self.reload();
    }

    /// Looks at the folder again. What arrived during the pause is treated
    /// like what arrived while Sub20 was closed: more than [`PILE`] clips to
    /// compress are held for the question.
    pub fn resume(&self) {
        if self.paused.swap(false, Ordering::SeqCst) {
            self.launched.store(true, Ordering::SeqCst);
            // Canceled clips are new again, as at a start: in a pile, they are asked about.
            self.shared.canceled.lock().expect("canceled lock").clear();
            self.reload();
        }
    }

    pub fn status(&self) -> WatchStatus {
        self.shared.status.lock().expect("status lock").clone()
    }

    /// Stops the current scan loop and starts a new one if the settings ask
    /// for it. Clips that failed for a reason that passes are tried again.
    /// Must be called from within a Tokio runtime.
    pub fn reload(&self) {
        if let Some(stop) = self.stop.lock().expect("stop lock").take() {
            let _ = stop.send(true);
        }
        let config = self.shared.engine.settings().get().watch;
        // Switching the watch off ends a pause; switching it on again watches.
        if !config.enabled {
            self.paused.store(false, Ordering::SeqCst);
        }
        let paused = self.paused.load(Ordering::SeqCst);
        // A pause keeps the question for the first scan after it.
        let ask = !paused && self.launched.swap(false, Ordering::SeqCst);
        let retried = {
            let mut stuck = self.shared.stuck.lock().expect("stuck lock");
            self.shared.reloads.fetch_add(1, Ordering::SeqCst);
            std::mem::take(&mut *stuck).len() as u32
        };
        let mut status = self.shared.status.lock().expect("status lock");
        // A question about a pile stays open while the folder stays the same.
        let mut held = self.shared.held.lock().expect("held lock");
        if !config.enabled || config.folder != status.folder {
            *held = None;
        }
        let waiting = held.as_ref().map_or(0, |keys| keys.len() as u32);
        drop(held);
        *status = WatchStatus {
            done: status.done,
            failed: status.failed.saturating_sub(retried),
            benched: status.benched,
            waiting,
            // Jobs outlive a reload, and a paused watch runs no scan to count them.
            in_progress: self.shared.in_flight.lock().expect("flight lock").len() as u32,
            ..WatchStatus::default()
        };
        if !config.enabled {
            return;
        }
        let Some(folder) = config.folder.clone().filter(|f| f.is_dir()) else {
            status.problem = Some("Choose a folder that exists.".into());
            return;
        };
        if config.output_mode == OutputMode::Folder && config.output_folder.is_none() {
            status.problem = Some("Choose where the results go.".into());
            return;
        }
        status.folder = Some(folder.clone());
        if paused {
            status.paused = true;
            return;
        }
        status.running = true;
        drop(status);

        // A different folder starts from a clean slate.
        {
            let mut memory = self.shared.memory.lock().expect("memory lock");
            if memory.folder.as_ref() != Some(&folder) {
                *memory = Memory { folder: Some(folder.clone()), ..Memory::default() };
            }
        }

        let (stop_tx, stop_rx) = watch::channel(false);
        *self.stop.lock().expect("stop lock") = Some(stop_tx);
        tokio::spawn(scan_loop(self.shared.clone(), config, folder, stop_rx, ask));
    }

    /// Answers the question about clips that arrived while Sub20 was closed:
    /// compress them, or skip them for good.
    pub fn decide(&self, compress: bool) {
        let Some(held) = self.shared.held.lock().expect("held lock").take() else { return };
        if !compress {
            let mut memory = self.shared.memory.lock().expect("memory lock");
            for k in held {
                if let Some(print) = fingerprint(Path::new(&k)) {
                    memory.files.insert(k, Seen { print, outcome: Outcome::Skipped });
                }
            }
            save(&self.shared, &memory);
        }
        self.shared.status.lock().expect("status lock").waiting = 0;
    }
}

/// Files that are new or changed since the watch last handled them.
fn arrivals(files: &[Found], memory: &Memory, in_flight: &HashSet<String>) -> Vec<String> {
    files
        .iter()
        .filter_map(|found| {
            let k = key(&found.path);
            let print = fingerprint(&found.path)?;
            let handled = memory.files.get(&k).is_some_and(|seen| seen.print == print);
            (!handled && !in_flight.contains(&k)).then_some(k)
        })
        .collect()
}

fn candidates(root: &Path, recursive: bool, skip: Option<&Path>) -> Vec<Found> {
    let mut found = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let Ok(kind) = entry.file_type() else { continue };
            // A link is followed, as before: to a folder, or to a video.
            let linked = kind.is_symlink();
            if kind.is_dir() || (linked && path.is_dir()) {
                // Never descend into our own output or "processed" folders.
                if recursive && name != "processed" && Some(path.as_path()) != skip {
                    pending.push(path);
                }
                continue;
            }
            let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            if is_video(&path) && !looks_generated(&stem) {
                let listed =
                    if linked { fingerprint(&path) } else { entry.metadata().ok().as_ref().and_then(print_of) };
                found.push(Found { path, listed });
            }
        }
    }
    found.sort_by(|a, b| a.path.cmp(&b.path));
    found
}

async fn scan_loop(
    shared: Arc<Shared>,
    config: WatchSettings,
    folder: PathBuf,
    mut stop: watch::Receiver<bool>,
    mut ask: bool,
) {
    let mut settling: HashMap<String, (Fingerprint, Instant)> = HashMap::new();
    loop {
        scan(&shared, &config, &folder, &mut settling, ask);
        ask = false;
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_secs(u64::from(config.poll_seconds))) => {}
            _ = stop.changed() => return,
        }
    }
}

fn scan(
    shared: &Arc<Shared>,
    config: &WatchSettings,
    folder: &Path,
    settling: &mut HashMap<String, (Fingerprint, Instant)>,
    ask: bool,
) {
    let skip = match config.output_mode {
        OutputMode::Folder => config.output_folder.as_deref(),
        OutputMode::SameFolder | OutputMode::Replace => None,
    };
    let files = candidates(folder, config.recursive, skip);
    let now = Instant::now();

    let mut memory = shared.memory.lock().expect("memory lock");
    if !memory.baselined {
        if config.existing == Existing::NewOnly {
            for found in &files {
                if let Some(print) = fingerprint(&found.path) {
                    memory.files.insert(key(&found.path), Seen { print, outcome: Outcome::Skipped });
                }
            }
        }
        memory.baselined = true;
        save(shared, &memory);
    }

    // Many clips that arrived while Sub20 was closed wait for a question,
    // rather than all starting at once on a computer that may be busy. On
    // the bench they cost nothing, so there is nothing to ask.
    let mut pile = None;
    if ask && config.compress {
        let new = arrivals(&files, &memory, &shared.in_flight.lock().expect("flight lock"));
        if new.len() > PILE {
            pile = Some(new.len() as u32);
            shared.status.lock().expect("status lock").waiting = new.len() as u32;
            *shared.held.lock().expect("held lock") = Some(new.into_iter().collect());
        }
    }
    let held = shared.held.lock().expect("held lock").clone().unwrap_or_default();

    let mut ready = Vec::new();
    for Found { path, listed } in files {
        let k = key(&path);
        if held.contains(&k) {
            continue;
        }
        // Most files are ones handled long ago, and the listing says so
        // without opening them (thousands, in a busy clip folder).
        let seen = memory.files.get(&k).map(|seen| seen.print);
        if listed.is_some() && listed == seen {
            continue;
        }
        let Some(print) = fingerprint(&path) else { continue };
        if memory.files.get(&k).is_some_and(|seen| seen.print == print) {
            continue; // Already handled in this exact state.
        }
        if shared.in_flight.lock().expect("flight lock").contains(&k) {
            continue;
        }
        if shared.canceled.lock().expect("canceled lock").get(&k) == Some(&print)
            || shared.stuck.lock().expect("stuck lock").get(&k) == Some(&print)
        {
            continue;
        }
        match settling.get(&k) {
            Some((previous, since)) if *previous == print => {
                if now.duration_since(*since) >= Duration::from_secs(u64::from(config.stable_seconds)) {
                    settling.remove(&k);
                    ready.push((path, k, print));
                }
            }
            _ => {
                settling.insert(k, (print, now));
            }
        }
    }
    if !config.compress && !ready.is_empty() {
        // Marked first, so a clip is handed over once, whatever the bench
        // then does with it.
        for (_, k, print) in &ready {
            memory.files.insert(k.clone(), Seen { print: *print, outcome: Outcome::Benched });
        }
        save(shared, &memory);
        drop(memory);
        let count = ready.len() as u32;
        (shared.hand)(Arrival::Bench(ready.into_iter().map(|(path, _, _)| path).collect()));
        shared.status.lock().expect("status lock").benched += count;
        ready = Vec::new();
    } else {
        drop(memory);
    }
    // Said with no lock held, as the bench is: the shell may ask the status.
    if let Some(count) = pile {
        (shared.hand)(Arrival::Pile(count));
    }

    for (path, k, print) in ready {
        dispatch(shared, config, path, k, print);
    }
    let mut status = shared.status.lock().expect("status lock");
    status.last_scan = history::now();
    status.in_progress = shared.in_flight.lock().expect("flight lock").len() as u32;
}

fn key(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn save(shared: &Shared, memory: &Memory) {
    if let Ok(text) = serde_json::to_string(memory) {
        if let Err(e) = write_atomic(&shared.memory_path, &text) {
            log::warn!("could not save folder-watch state: {e}");
        }
    }
}

fn dispatch(shared: &Arc<Shared>, config: &WatchSettings, path: PathBuf, k: String, print: Fingerprint) {
    let settings = shared.engine.settings().get();
    let options = config
        .profile
        .as_deref()
        .and_then(|name| settings.profile(name))
        .map(|p| p.options.clone())
        .unwrap_or_else(|| settings.default_options());
    let output_dir = match config.output_mode {
        OutputMode::Folder => config.output_folder.clone(),
        OutputMode::SameFolder | OutputMode::Replace => None,
    };
    shared.in_flight.lock().expect("flight lock").insert(k.clone());
    let reloads = shared.reloads.load(Ordering::SeqCst);
    let (_, outcome) = shared.engine.submit_and_wait(JobSpec {
        input: path.clone(),
        trim: None,
        options,
        output_dir,
        origin: Origin::Watch,
        output_name: None,
        replace_original: false,
    });

    let shared = shared.clone();
    let originals = config.originals;
    tokio::spawn(async move {
        let result =
            outcome.await.unwrap_or_else(|_| Err(Failure { message: "the job was dropped".into(), passes: false }));
        if matches!(&result, Err(failure) if failure.message == CANCELED) {
            // Not a failure: recorded as one, the clip would never be compressed.
            shared.canceled.lock().expect("canceled lock").insert(k.clone(), print);
            shared.in_flight.lock().expect("flight lock").remove(&k);
            let mut status = shared.status.lock().expect("status lock");
            status.in_progress = shared.in_flight.lock().expect("flight lock").len() as u32;
            return;
        }
        let outcome = match &result {
            // Cut short by its source: the original stays, as it holds more.
            Ok(result) if originals == Originals::Delete && result.short_of.is_some() => Outcome::Done,
            Ok(result) => {
                let to_bin = |file: &Path| shared.engine.to_bin(file);
                if let Err(e) = put_away(&path, &result.output, originals, to_bin) {
                    log::warn!("folder watch could not tidy {}: {e}", path.display());
                }
                Outcome::Done
            }
            Err(failure) => {
                log::warn!("folder watch could not compress {}: {failure}", path.display());
                Outcome::Failed
            }
        };
        let mut again = false;
        if matches!(&result, Err(failure) if failure.passes) {
            let mut stuck = shared.stuck.lock().expect("stuck lock");
            again = shared.reloads.load(Ordering::SeqCst) != reloads;
            if !again {
                stuck.insert(k.clone(), print);
            }
        } else {
            let mut memory = shared.memory.lock().expect("memory lock");
            memory.files.insert(k.clone(), Seen { print, outcome });
            save(&shared, &memory);
        }
        // Only now, so no scan finds the clip neither in progress nor handled.
        shared.in_flight.lock().expect("flight lock").remove(&k);
        let mut status = shared.status.lock().expect("status lock");
        match outcome {
            Outcome::Done => status.done += 1,
            _ if again => {}
            _ => status.failed += 1,
        }
        status.in_progress = shared.in_flight.lock().expect("flight lock").len() as u32;
    });
}

/// Applies the "what happens to the original" choice after a good result.
/// "Delete" sends it to the system bin through `to_bin`, never deletes it
/// for good: an original only ever goes to the bin (CLAUDE.md, hard rules).
fn put_away(
    source: &Path,
    output: &Path,
    originals: Originals,
    to_bin: impl Fn(&Path) -> std::io::Result<()>,
) -> std::io::Result<()> {
    match originals {
        Originals::Keep => Ok(()),
        Originals::Delete => to_bin(source),
        Originals::Move => {
            let dir = output.parent().unwrap_or(Path::new(".")).join("processed");
            std::fs::create_dir_all(&dir)?;
            // Two originals of one name finishing at once must not both pick
            // the free name: `rename` replaces, and the first would be lost.
            let naming = crate::output::naming();
            let name = source.file_name().unwrap_or_default();
            let mut destination = dir.join(name);
            let mut n = 2;
            while destination.exists() {
                let stem = source.file_stem().unwrap_or_default().to_string_lossy();
                let ext = source.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
                destination = dir.join(format!("{stem}-{n}{ext}"));
                n += 1;
            }
            if std::fs::rename(source, &destination).is_ok() {
                return Ok(());
            }
            // Rename fails across drives: hold the name with an empty file,
            // then copy without the lock (a copy can take a while) and delete.
            std::fs::OpenOptions::new().write(true).create_new(true).open(&destination)?;
            drop(naming);
            if let Err(error) = std::fs::copy(source, &destination) {
                // The source was never touched, so the copy is never the only one.
                let _ = std::fs::remove_file(&destination);
                return Err(error);
            }
            std::fs::remove_file(source)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clip_folders_are_offered_only_where_they_exist() {
        let videos = tempfile::tempdir().unwrap();
        assert!(clip_folders_in(videos.path()).is_empty());

        std::fs::create_dir_all(videos.path().join("NVIDIA").join("The Finals")).unwrap();
        std::fs::write(videos.path().join("Captures"), b"a file, not a folder").unwrap();
        let found = clip_folders_in(videos.path());
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].app, "NVIDIA app");
        assert_eq!(found[0].path, videos.path().join("NVIDIA"));
        assert!(found[0].recursive, "the NVIDIA app saves a folder per game");

        std::fs::remove_file(videos.path().join("Captures")).unwrap();
        std::fs::create_dir(videos.path().join("Captures")).unwrap();
        let apps: Vec<_> = clip_folders_in(videos.path()).into_iter().map(|f| f.app).collect();
        assert_eq!(apps, ["NVIDIA app", "Xbox Game Bar"]);

        std::fs::create_dir(videos.path().join("Radeon ReLive")).unwrap();
        let found = clip_folders_in(videos.path());
        assert_eq!(
            found.iter().map(|f| f.app.as_str()).collect::<Vec<_>>(),
            ["NVIDIA app", "Xbox Game Bar", "AMD Adrenalin"]
        );
        assert_eq!(found[2].path, videos.path().join("Radeon ReLive"));
        assert!(found[2].recursive);
    }

    #[test]
    fn finds_videos_and_skips_our_own_output() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("sub")).unwrap();
        std::fs::create_dir_all(root.join("processed")).unwrap();
        for name in ["a.mp4", "b.MOV", "notes.txt", "a-10mb.mp4", ".hidden.mp4", "sub/c.mkv", "processed/d.mp4"] {
            std::fs::write(root.join(name), b"x").unwrap();
        }
        let names = |recursive| -> Vec<String> {
            candidates(root, recursive, None)
                .iter()
                .map(|found| found.path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"))
                .collect()
        };
        assert_eq!(names(false), ["a.mp4", "b.MOV"]);
        // A closed file's listing agrees with the file itself, so a handled
        // file is skipped without being opened.
        for found in candidates(root, true, None) {
            assert!(found.listed.is_some());
            assert_eq!(found.listed, fingerprint(&found.path), "{}", found.path.display());
        }
        assert_eq!(names(true), ["a.mp4", "b.MOV", "sub/c.mkv"]);
    }

    /// A watcher as Sub20 makes one at launch, over `inbox`, new files only,
    /// compressing straight away.
    fn launch(root: &Path, inbox: &Path) -> Watcher {
        launch_with(root, inbox, true, piles(&Arc::default()))
    }

    /// A compressing watch's hand: notes each pile it is told about.
    fn piles(said: &Arc<Mutex<Vec<u32>>>) -> Hand {
        let said = said.clone();
        Arc::new(move |arrival| match arrival {
            Arrival::Pile(count) => said.lock().unwrap().push(count),
            Arrival::Bench(_) => panic!("a compressing watch benched a clip"),
        })
    }

    fn launch_with(root: &Path, inbox: &Path, compress: bool, bench: Hand) -> Watcher {
        let engine = Engine::new(&root.join("data"), &root.join("work"), Vec::new(), Arc::new(|_| {}));
        engine
            .settings()
            .update(|s| {
                s.watch.enabled = true;
                s.watch.folder = Some(inbox.to_path_buf());
                s.watch.compress = compress;
                s.watch.stable_seconds = 2;
                s.watch.poll_seconds = 2;
            })
            .unwrap();
        let watcher = Watcher::new(engine, &root.join("data"), bench);
        watcher.reload();
        watcher
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn new_clips_go_on_the_bench_once_and_are_not_compressed() {
        let dir = tempfile::tempdir().unwrap();
        let inbox = dir.path().join("inbox");
        std::fs::create_dir_all(&inbox).unwrap();
        std::fs::write(inbox.join("old.mp4"), b"already there").unwrap();
        let handed: Arc<Mutex<Vec<PathBuf>>> = Arc::default();
        let bench = |handed: &Arc<Mutex<Vec<PathBuf>>>| -> Hand {
            let handed = handed.clone();
            Arc::new(move |arrival| match arrival {
                Arrival::Bench(paths) => handed.lock().unwrap().extend(paths),
                Arrival::Pile(_) => panic!("the bench was asked about a pile"),
            })
        };

        let first = launch_with(dir.path(), &inbox, false, bench(&handed));
        tokio::time::sleep(Duration::from_millis(300)).await;
        // Seven at once: on the bench there is no question about a pile.
        for n in 1..=7 {
            std::fs::write(inbox.join(format!("clip{n}.mp4")), b"not really a video").unwrap();
        }
        // Settled after two scans two seconds apart.
        tokio::time::sleep(Duration::from_millis(4600)).await;
        let mut names: Vec<_> =
            handed.lock().unwrap().iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
        names.sort();
        assert_eq!(names, (1..=7).map(|n| format!("clip{n}.mp4")).collect::<Vec<_>>(), "not the one already there");
        let status = first.status();
        assert_eq!((status.waiting, status.benched, status.in_progress, status.done), (0, 7, 0, 0), "{status:?}");
        drop(first);

        // A relaunch doesn't hand them over again.
        let again = launch_with(dir.path(), &inbox, false, bench(&handed));
        tokio::time::sleep(Duration::from_millis(4600)).await;
        assert_eq!(handed.lock().unwrap().len(), 7);
        assert_eq!(again.status().benched, 0);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_pile_that_arrived_while_closed_waits_for_an_answer() {
        let dir = tempfile::tempdir().unwrap();
        let inbox = dir.path().join("inbox");
        std::fs::create_dir_all(&inbox).unwrap();

        // The first run only notes what is already there.
        let first = launch(dir.path(), &inbox);
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert_eq!(first.status().waiting, 0);
        drop(first);

        // Seven clips land while Sub20 is closed.
        for n in 1..=7 {
            std::fs::write(inbox.join(format!("clip{n}.mp4")), b"not really a video").unwrap();
        }
        let said: Arc<Mutex<Vec<u32>>> = Arc::default();
        let again = launch_with(dir.path(), &inbox, true, piles(&said));
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert_eq!(again.status().waiting, 7, "{:?}", again.status());
        // The shell is told once, so it can say so when there is no window.
        assert_eq!(*said.lock().unwrap(), [7]);

        // Skipped: they are never sent, even once they have settled.
        again.decide(false);
        assert_eq!(again.status().waiting, 0);
        tokio::time::sleep(Duration::from_secs(5)).await;
        let status = again.status();
        assert_eq!((status.in_progress, status.done, status.failed), (0, 0, 0), "{status:?}");
        assert_eq!(*said.lock().unwrap(), [7], "later scans say nothing more");

        // A third launch doesn't ask about them again.
        let third = launch(dir.path(), &inbox);
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert_eq!(third.status().waiting, 0);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_few_clips_that_arrived_while_closed_are_not_asked_about() {
        let dir = tempfile::tempdir().unwrap();
        let inbox = dir.path().join("inbox");
        std::fs::create_dir_all(&inbox).unwrap();
        drop(launch(dir.path(), &inbox));
        tokio::time::sleep(Duration::from_millis(300)).await;
        for n in 1..=PILE {
            std::fs::write(inbox.join(format!("clip{n}.mp4")), b"x").unwrap();
        }
        let said: Arc<Mutex<Vec<u32>>> = Arc::default();
        let again = launch_with(dir.path(), &inbox, true, piles(&said));
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert_eq!(again.status().waiting, 0);
        assert!(said.lock().unwrap().is_empty());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_paused_watch_looks_again_on_resume_and_asks_about_a_pile() {
        let dir = tempfile::tempdir().unwrap();
        let inbox = dir.path().join("inbox");
        std::fs::create_dir_all(&inbox).unwrap();
        let said: Arc<Mutex<Vec<u32>>> = Arc::default();
        let watcher = launch_with(dir.path(), &inbox, true, piles(&said));
        tokio::time::sleep(Duration::from_millis(300)).await;

        watcher.pause();
        let status = watcher.status();
        assert!(status.paused && !status.running, "{status:?}");
        // A settings save during the pause doesn't start it again.
        watcher.reload();
        assert!(watcher.status().paused);

        // Seven clips arrive and settle while paused: nothing looks at them.
        for n in 1..=7 {
            std::fs::write(inbox.join(format!("clip{n}.mp4")), b"not really a video").unwrap();
        }
        tokio::time::sleep(Duration::from_secs(5)).await;
        let status = watcher.status();
        assert_eq!((status.waiting, status.in_progress, status.failed), (0, 0, 0), "{status:?}");

        // On resume they are a pile, held for the question.
        watcher.resume();
        tokio::time::sleep(Duration::from_millis(300)).await;
        let status = watcher.status();
        assert!(status.running && !status.paused, "{status:?}");
        assert_eq!(status.waiting, 7, "{status:?}");
        // Told once, as at launch: resuming from the tray has no window to ask.
        assert_eq!(*said.lock().unwrap(), [7]);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_pause_ends_when_the_watch_is_switched_off() {
        let dir = tempfile::tempdir().unwrap();
        let inbox = dir.path().join("inbox");
        std::fs::create_dir_all(&inbox).unwrap();
        let watcher = launch(dir.path(), &inbox);
        watcher.pause();
        let settings = watcher.shared.engine.settings();
        settings.update(|s| s.watch.enabled = false).unwrap();
        watcher.reload();
        assert!(!watcher.status().paused);
        settings.update(|s| s.watch.enabled = true).unwrap();
        watcher.reload();
        let status = watcher.status();
        assert!(status.running && !status.paused, "{status:?}");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_watch_with_a_problem_does_not_pause() {
        let dir = tempfile::tempdir().unwrap();
        let inbox = dir.path().join("inbox");
        // The folder doesn't exist yet: the watch shows that problem.
        let watcher = launch(dir.path(), &inbox);
        watcher.pause();
        assert!(!watcher.status().paused);
        std::fs::create_dir_all(&inbox).unwrap();
        watcher.reload();
        let status = watcher.status();
        assert!(status.running && !status.paused, "{status:?}");
    }

    #[test]
    fn moving_originals_never_overwrites() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("clip.mp4");
        let output = dir.path().join("clip-10mb.mp4");
        std::fs::create_dir_all(dir.path().join("processed")).unwrap();
        std::fs::write(dir.path().join("processed/clip.mp4"), b"earlier").unwrap();
        std::fs::write(&source, b"original").unwrap();
        put_away(&source, &output, Originals::Move, |_: &Path| panic!("moving uses no bin")).unwrap();
        assert!(!source.exists());
        assert_eq!(std::fs::read(dir.path().join("processed/clip.mp4")).unwrap(), b"earlier");
        assert_eq!(std::fs::read(dir.path().join("processed/clip-2.mp4")).unwrap(), b"original");
    }

    #[test]
    fn originals_moved_at_once_never_take_one_name() {
        // A recursive watch with one results folder: same-named clips from
        // different subfolders finishing in the same instant.
        const AT_ONCE: usize = 8;
        for round in 0..50 {
            let dir = tempfile::tempdir().unwrap();
            let output = dir.path().join("clip-10mb.mp4");
            // Written before the threads start, so a failed write fails the test instead of leaving the others at the barrier.
            let sources: Vec<PathBuf> = (0..AT_ONCE)
                .map(|n| {
                    let folder = dir.path().join(format!("game-{n}"));
                    std::fs::create_dir_all(&folder).unwrap();
                    let source = folder.join("clip.mp4");
                    std::fs::write(&source, n.to_string()).unwrap();
                    source
                })
                .collect();
            let start = std::sync::Barrier::new(AT_ONCE);
            std::thread::scope(|scope| {
                for source in &sources {
                    let (output, start) = (&output, &start);
                    scope.spawn(move || {
                        start.wait();
                        put_away(source, output, Originals::Move, |_: &Path| panic!("moving uses no bin")).unwrap();
                    });
                }
            });
            let mut kept: Vec<String> = std::fs::read_dir(dir.path().join("processed"))
                .unwrap()
                .map(|entry| std::fs::read_to_string(entry.unwrap().path()).unwrap())
                .collect();
            kept.sort();
            assert_eq!(
                kept,
                (0..AT_ONCE).map(|n| n.to_string()).collect::<Vec<_>>(),
                "round {round}: an original was lost"
            );
        }
    }

    #[test]
    fn an_original_gone_before_it_is_moved_leaves_nothing_in_processed() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("clip.mp4");
        let moved = put_away(&source, &dir.path().join("clip-10mb.mp4"), Originals::Move, |_: &Path| {
            panic!("moving uses no bin")
        });
        assert!(moved.is_err(), "nothing to move");
        assert_eq!(std::fs::read_dir(dir.path().join("processed")).unwrap().count(), 0, "no empty file holds its name");
    }

    #[test]
    fn deleting_originals_sends_them_to_the_bin() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("clip.mp4");
        std::fs::write(&source, b"original").unwrap();
        let binned = std::sync::Mutex::new(Vec::new());
        put_away(&source, &dir.path().join("clip-10mb.mp4"), Originals::Delete, |file: &Path| {
            binned.lock().unwrap().push(file.to_path_buf());
            Ok(())
        })
        .unwrap();
        assert_eq!(*binned.lock().unwrap(), std::slice::from_ref(&source));
        assert!(source.exists(), "only the bin may take it; the fake bin kept it");
    }
}
