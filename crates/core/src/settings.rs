//! Settings and saved profiles, kept in one JSON file.

use std::path::{Path, PathBuf};
use std::sync::RwLock;

use serde::{Deserialize, Serialize};

use crate::encoders::Codec;
use crate::error::{Error, IoContext, Result};
use crate::job::{AudioChoice, Container, Effort, EncodeOptions, MAX_CQ, MIN_CQ};

/// A named set of options.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub name: String,
    pub options: EncodeOptions,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum OutputMode {
    /// Next to the original.
    #[default]
    SameFolder,
    /// In one chosen folder.
    Folder,
    /// In place of the original, which goes to the Recycle Bin. Manual jobs
    /// only: the folder watch treats it as `SameFolder`.
    Replace,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Originals {
    #[default]
    Keep,
    Delete,
    /// Move into a `processed` folder beside the result.
    Move,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Existing {
    /// Only compress files that arrive after the watch starts.
    #[default]
    NewOnly,
    /// Also compress what is already in the folder.
    ProcessExisting,
}

/// Compress whatever lands in a folder.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WatchSettings {
    pub enabled: bool,
    pub folder: Option<PathBuf>,
    /// Profile to use. `None` uses the default profile.
    pub profile: Option<String>,
    pub output_mode: OutputMode,
    pub output_folder: Option<PathBuf>,
    pub originals: Originals,
    pub existing: Existing,
    pub recursive: bool,
    /// A file must stop changing for this long before it is picked up.
    pub stable_seconds: u32,
    /// How often the folder is scanned.
    pub poll_seconds: u32,
    /// Say so with a system notification when a watched clip is ready
    /// (held while a game or other full-screen app has the focus).
    pub notify: bool,
    /// Compress a new clip straight away. Off, it goes on the bench to be
    /// trimmed first (plan 7's 7.12; off also for watches set up before).
    pub compress: bool,
    /// Closing the window leaves the watch running from the tray (Windows;
    /// plan 7). Off by default, so closing quits as it always did.
    pub keep_watching: bool,
    /// Start Sub20 in the tray at sign-in, through a Run value under HKCU
    /// that the shell writes and removes to match (Windows; plan 7's 7.9).
    /// Only with `keep_watching` on, which `tidy()` enforces.
    pub start_at_sign_in: bool,
}

impl Default for WatchSettings {
    fn default() -> Self {
        WatchSettings {
            enabled: false,
            folder: None,
            profile: None,
            output_mode: OutputMode::SameFolder,
            output_folder: None,
            originals: Originals::Keep,
            existing: Existing::NewOnly,
            recursive: false,
            stable_seconds: 5,
            poll_seconds: 5,
            notify: true,
            compress: false,
            keep_watching: false,
            start_at_sign_in: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub profiles: Vec<Profile>,
    /// Name of the profile new sessions start with.
    pub default_profile: String,
    /// Quick-pick sizes in MB.
    pub sizes: Vec<f64>,
    /// Encoders the user switched off. They are never picked automatically.
    pub disabled_encoders: Vec<String>,
    pub output_mode: OutputMode,
    pub output_folder: Option<PathBuf>,
    pub history_enabled: bool,
    /// Drop history entries older than this many days. Zero keeps them.
    pub history_keep_days: u32,
    /// Videos compressed at the same time. Zero decides automatically.
    pub parallel_jobs: u32,
    /// Folder that holds `ffmpeg` and `ffprobe`, when not found automatically.
    pub ffmpeg_folder: Option<PathBuf>,
    pub watch: WatchSettings,
    /// Ask GitHub for a newer release at startup. The only request the app
    /// makes on its own; nothing about the user is sent.
    pub check_updates: bool,
    /// The options in force when the app last closed, so the next launch
    /// starts where this one left off. `None` starts from the default profile.
    pub last_options: Option<EncodeOptions>,
}

impl Default for Settings {
    fn default() -> Self {
        let base = EncodeOptions { target_mb: DEFAULT_TARGET_MB, ..EncodeOptions::default() };
        Settings {
            profiles: vec![
                Profile { name: "Everyday".into(), options: base.clone() },
                Profile {
                    name: "Sharper (HEVC)".into(),
                    options: EncodeOptions { codec: Codec::Hevc, effort: Effort::P5, ..base.clone() },
                },
                Profile {
                    name: "Smallest (AV1)".into(),
                    options: EncodeOptions {
                        codec: Codec::Av1,
                        effort: Effort::P5,
                        container: Container::Mkv,
                        audio: AudioChoice::Opus,
                        ..base
                    },
                },
            ],
            default_profile: "Everyday".into(),
            sizes: DISCORD_SIZES.to_vec(),
            disabled_encoders: vec!["libaom-av1".into()],
            output_mode: OutputMode::SameFolder,
            output_folder: None,
            history_enabled: true,
            history_keep_days: 0,
            parallel_jobs: 0,
            ffmpeg_folder: None,
            watch: WatchSettings::default(),
            check_updates: true,
            last_options: None,
        }
    }
}

/// The size a fresh install aims at: Discord's free upload limit since
/// August 2026.
pub const DEFAULT_TARGET_MB: f64 = 20.0;

/// Discord's upload limits, in MB: free, Nitro Basic, a server boost, Nitro.
/// The size picker offers these until the user changes the list.
pub const DISCORD_SIZES: [f64; 4] = [20.0, 50.0, 100.0, 1024.0];

/// The lists a fresh install had before the current one: the first Discord
/// tiers, then a server boost taken to be 500 MB (it is 100). A list still
/// equal to one of them was never edited, so it moves to the current one.
const OLD_DEFAULT_SIZES: [[f64; 4]; 2] = [[20.0, 50.0, 100.0, 500.0], [20.0, 50.0, 500.0, 1024.0]];

/// Largest size the app accepts, in MB (50 GB).
pub const MAX_TARGET_MB: f64 = 51_200.0;

fn tidy_options(options: &mut EncodeOptions) {
    if !options.target_mb.is_finite() || options.target_mb <= 0.0 {
        options.target_mb = DEFAULT_TARGET_MB;
    }
    options.target_mb = options.target_mb.min(MAX_TARGET_MB);
    options.audio_kbps = options.audio_kbps.clamp(16, 512);
    options.min_auto_height = options.min_auto_height.clamp(144, 2160);
    options.video_kbps = options.video_kbps.filter(|k| k.is_finite() && *k > 0.0);
    options.cq_value = options.cq_value.clamp(MIN_CQ, MAX_CQ);
    // CQ 0 appeared in profiles from the old shared scale. Move that legacy
    // value to the new minimum; values above the scale remain invalid.
    options.cq = options
        .cq
        .map(|quality| quality.max(MIN_CQ))
        .filter(|quality| *quality <= MAX_CQ);
    if let Some(quality) = options.cq {
        options.cq_value = quality;
    }
    // These modes ignore CQ. Park the attempt without losing its slider value,
    // so clearing the mode later does not silently re-enable it.
    if options.video_kbps.is_some() || options.audio_only {
        options.cq = None;
    }
    options.max_fps = options.max_fps.filter(|f| f.is_finite() && *f > 0.0);
    options.max_short_side = options.max_short_side.filter(|s| *s >= 16);
    options.max_width = options.max_width.filter(|w| *w >= 16);
    options.max_height = options.max_height.filter(|h| *h >= 16);
    if let Some(name) = &options.encoder {
        match crate::encoders::find(name) {
            Some(encoder) => options.codec = encoder.codec,
            None => options.encoder = None,
        }
    }
}

impl Settings {
    /// Repairs anything out of range, so the rest of the app can trust it.
    pub fn tidy(&mut self) {
        self.sizes.retain(|s| s.is_finite() && *s > 0.0 && *s <= MAX_TARGET_MB);
        self.sizes.sort_by(|a, b| a.total_cmp(b));
        self.sizes.dedup();
        if self.sizes.is_empty() || OLD_DEFAULT_SIZES.iter().any(|old| self.sizes == *old) {
            self.sizes = DISCORD_SIZES.to_vec();
        }

        let mut seen = std::collections::HashSet::new();
        self.profiles.retain_mut(|p| {
            p.name = p.name.trim().to_string();
            !p.name.is_empty() && seen.insert(p.name.clone())
        });
        if self.profiles.is_empty() {
            self.profiles = Settings::default().profiles;
        }
        for profile in &mut self.profiles {
            tidy_options(&mut profile.options);
        }
        if let Some(options) = &mut self.last_options {
            tidy_options(options);
        }
        if !self.profiles.iter().any(|p| p.name == self.default_profile) {
            self.default_profile = self.profiles[0].name.clone();
        }

        self.disabled_encoders.retain(|name| crate::encoders::find(name).is_some());
        self.disabled_encoders.sort();
        self.disabled_encoders.dedup();
        self.parallel_jobs = self.parallel_jobs.min(8);
        self.history_keep_days = self.history_keep_days.min(3650);
        self.watch.stable_seconds = self.watch.stable_seconds.clamp(2, 60);
        self.watch.poll_seconds = self.watch.poll_seconds.clamp(2, 300);
        // Replacing files in the folder being watched would feed the watch.
        if self.watch.output_mode == OutputMode::Replace {
            self.watch.output_mode = OutputMode::SameFolder;
        }
        // A start at sign-in with nothing to keep watching would be a
        // process with no window and no icon.
        if !self.watch.keep_watching {
            self.watch.start_at_sign_in = false;
        }
        if let Some(name) = &self.watch.profile {
            if !self.profiles.iter().any(|p| &p.name == name) {
                self.watch.profile = None;
            }
        }
    }

    pub fn profile(&self, name: &str) -> Option<&Profile> {
        self.profiles.iter().find(|p| p.name == name)
    }

    /// Options of the default profile.
    pub fn default_options(&self) -> EncodeOptions {
        self.profile(&self.default_profile)
            .or_else(|| self.profiles.first())
            .map(|p| p.options.clone())
            .unwrap_or_default()
    }
}

/// Reads a JSON file Sub20 keeps, ignoring a byte-order mark: Windows
/// PowerShell 5 and older Notepad put one at the start of a file they save,
/// and a hand-edited settings file must not read as damaged.
pub(crate) fn read_json(path: &Path) -> std::io::Result<String> {
    let text = std::fs::read_to_string(path)?;
    Ok(match text.strip_prefix('﻿') {
        Some(rest) => rest.to_string(),
        None => text,
    })
}

/// Writes `text` to `path` so that a crash never leaves half a file.
pub(crate) fn write_atomic(path: &Path, text: &str) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).ctx("could not create the settings folder")?;
    }
    let temp = path.with_extension("tmp");
    std::fs::write(&temp, text).ctx(format!("could not write {}", temp.display()))?;
    patiently(|| std::fs::rename(&temp, path)).ctx(format!("could not replace {}", path.display()))
}

/// Runs a removal or a rename, trying again for about five seconds while the
/// file is in use, backing off from 25 ms to 400 ms between tries. On Windows
/// a file can stay locked for a moment after it is written, or after the
/// FFmpeg writing it is killed (antivirus and the indexer open new files),
/// and both then fail with a sharing violation. On a CI runner Defender held
/// one for over a second. A file that is gone, or a name that is taken, is
/// final at once.
// shortcut: it sleeps where it is called, so a caller holding a lock the window's thread wants (the shell's OPENED around the bench) can hold the window up for as long; move those saves to a thread of their own if a lock ever lasts that long.
pub(crate) fn patiently<T>(attempt: impl FnMut() -> std::io::Result<T>) -> std::io::Result<T> {
    patiently_within(5_000, attempt)
}

/// [`patiently`] with its waiting budget in milliseconds, so a test can give up sooner.
fn patiently_within<T>(budget_ms: u64, mut attempt: impl FnMut() -> std::io::Result<T>) -> std::io::Result<T> {
    use std::io::ErrorKind::{AlreadyExists, NotFound};
    let mut pause = 25;
    let mut waited = 0;
    loop {
        match attempt() {
            Err(e) if !matches!(e.kind(), NotFound | AlreadyExists) && waited < budget_ms => {
                std::thread::sleep(std::time::Duration::from_millis(pause));
                waited += pause;
                pause = (pause * 2).min(400);
            }
            done => return done,
        }
    }
}

/// Opens `path` the way a scanner does, so Windows refuses to rename or
/// replace it, and lets it go about a second later.
#[cfg(all(test, windows))]
pub(crate) fn held_open(path: &Path) -> std::thread::JoinHandle<()> {
    use std::os::windows::fs::OpenOptionsExt;
    const FILE_SHARE_READ: u32 = 1;
    let file = std::fs::OpenOptions::new().read(true).share_mode(FILE_SHARE_READ).open(path).unwrap();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(1));
        drop(file);
    })
}

/// Settings in memory plus their file on disk.
pub struct SettingsStore {
    path: PathBuf,
    current: RwLock<Settings>,
}

impl SettingsStore {
    /// Loads settings, falling back to defaults when the file is missing or
    /// damaged. A damaged file is kept beside it as `settings.broken.json`.
    pub fn open(path: PathBuf) -> SettingsStore {
        let mut settings = match read_json(&path) {
            Ok(text) => match serde_json::from_str::<Settings>(&text) {
                Ok(settings) => settings,
                Err(e) => {
                    log::warn!("settings file is damaged ({e}); starting from defaults");
                    let _ = std::fs::rename(&path, path.with_extension("broken.json"));
                    Settings::default()
                }
            },
            Err(_) => Settings::default(),
        };
        settings.tidy();
        SettingsStore { path, current: RwLock::new(settings) }
    }

    pub fn get(&self) -> Settings {
        self.current.read().expect("settings lock").clone()
    }

    /// Replaces the settings and saves them. Returns what was stored, which
    /// may differ from the input where values were out of range.
    pub fn set(&self, mut settings: Settings) -> Result<Settings> {
        settings.tidy();
        let text =
            serde_json::to_string_pretty(&settings).map_err(|e| Error::Json { what: "settings".into(), source: e })?;
        write_atomic(&self.path, &text)?;
        *self.current.write().expect("settings lock") = settings.clone();
        Ok(settings)
    }

    pub fn update(&self, change: impl FnOnce(&mut Settings)) -> Result<Settings> {
        let mut settings = self.get();
        change(&mut settings);
        self.set(settings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A removal that fails with `kind` for its first `fails` calls, counting every call.
    fn flaky(
        fails: u32,
        kind: std::io::ErrorKind,
    ) -> (std::sync::Arc<std::sync::atomic::AtomicU32>, impl Fn() -> std::io::Result<()>) {
        use std::sync::atomic::Ordering;
        let calls = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        let counted = calls.clone();
        let remove = move || {
            if counted.fetch_add(1, Ordering::SeqCst) < fails {
                Err(std::io::Error::from(kind))
            } else {
                Ok(())
            }
        };
        (calls, remove)
    }

    #[test]
    fn a_locked_file_is_removed_once_it_is_let_go() {
        use std::sync::atomic::Ordering;
        // A killed FFmpeg's output stays locked for a moment on Windows.
        let (calls, remove) = flaky(3, std::io::ErrorKind::PermissionDenied);
        let _ = patiently(remove);
        assert_eq!(calls.load(Ordering::SeqCst), 4);

        // Already gone: nothing to wait for.
        let (calls, remove) = flaky(u32::MAX, std::io::ErrorKind::NotFound);
        let _ = patiently(remove);
        assert_eq!(calls.load(Ordering::SeqCst), 1);

        // Locked for good: it gives up once the budget is spent rather than hang the job.
        let (calls, remove) = flaky(u32::MAX, std::io::ErrorKind::PermissionDenied);
        let started = std::time::Instant::now();
        let _ = patiently_within(100, remove);
        assert!(calls.load(Ordering::SeqCst) > 1);
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
    }

    /// Settings, history, the bench and the watch's memory are all saved this way.
    #[cfg(windows)]
    #[test]
    fn a_file_held_open_for_a_moment_is_still_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        std::fs::write(&file, "old").unwrap();
        let held = held_open(&file);
        write_atomic(&file, "new").unwrap();
        held.join().unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "new");
    }

    #[test]
    fn defaults_are_tidy() {
        let mut settings = Settings::default();
        let before = settings.clone();
        settings.tidy();
        assert_eq!(settings, before);
        assert_eq!(settings.default_options().target_mb, DEFAULT_TARGET_MB);
    }

    #[test]
    fn tidy_repairs_bad_values() {
        let mut settings = Settings {
            sizes: vec![50.0, -1.0, 8.0, 8.0, f64::NAN],
            default_profile: "gone".into(),
            disabled_encoders: vec!["nope".into(), "libx265".into()],
            parallel_jobs: 99,
            ..Settings::default()
        };
        settings.profiles[0].options.target_mb = -3.0;
        settings.profiles[0].options.cq = Some(MAX_CQ + 1);
        settings.profiles[0].options.encoder = Some("hevc_nvenc".into());
        settings.profiles.push(Profile { name: "Everyday".into(), options: EncodeOptions::default() });
        settings.watch.poll_seconds = 0;
        settings.tidy();
        assert_eq!(settings.sizes, vec![8.0, 50.0]);
        assert_eq!(settings.default_profile, "Everyday");
        assert_eq!(settings.disabled_encoders, vec!["libx265".to_string()]);
        assert_eq!(settings.parallel_jobs, 8);
        assert_eq!(settings.profiles.len(), 3);
        assert_eq!(settings.profiles[0].options.target_mb, DEFAULT_TARGET_MB);
        assert_eq!(settings.profiles[0].options.cq, None);
        assert_eq!(settings.profiles[0].options.cq_value, crate::job::DEFAULT_CQ);
        // A named encoder decides the codec.
        assert_eq!(settings.profiles[0].options.codec, Codec::Hevc);
        assert_eq!(settings.watch.poll_seconds, 2);
    }

    #[test]
    fn the_last_options_are_kept_and_repaired() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let store = SettingsStore::open(path.clone());
        assert_eq!(store.get().last_options, None);

        let options = EncodeOptions { target_mb: 50.0, codec: Codec::Hevc, ..EncodeOptions::default() };
        store.update(|s| s.last_options = Some(options.clone())).unwrap();
        assert_eq!(SettingsStore::open(path.clone()).get().last_options, Some(options));

        std::fs::write(&path, r#"{"lastOptions":{"targetMb":-3}}"#).unwrap();
        let last = SettingsStore::open(path).get().last_options.unwrap();
        assert_eq!(last.target_mb, DEFAULT_TARGET_MB);
    }

    #[test]
    fn cq_slider_value_survives_disabling_and_legacy_profiles() {
        let mut settings = Settings::default();
        settings.profiles[0].options.cq = Some(28);
        settings.tidy();
        assert_eq!(settings.profiles[0].options.cq_value, 28);

        settings.profiles[0].options.cq = None;
        settings.tidy();
        assert_eq!(settings.profiles[0].options.cq, None);
        assert_eq!(settings.profiles[0].options.cq_value, 28);
        let saved = serde_json::to_value(&settings.profiles[0].options).unwrap();
        assert!(saved["cq"].is_null());
        assert_eq!(saved["cqValue"], 28);

        // A profile from before cqValue existed keeps its enabled value.
        settings.profiles[0].options = serde_json::from_value(serde_json::json!({ "cq": 31 })).unwrap();
        assert_eq!(settings.profiles[0].options.cq_value, crate::job::DEFAULT_CQ);
        settings.tidy();
        assert_eq!(settings.profiles[0].options.cq, Some(31));
        assert_eq!(settings.profiles[0].options.cq_value, 31);

        // Zero was valid on the old shared scale; migrate it to the new minimum.
        settings.profiles[0].options = serde_json::from_value(serde_json::json!({ "cq": 0 })).unwrap();
        settings.tidy();
        assert_eq!(settings.profiles[0].options.cq, Some(MIN_CQ));
        assert_eq!(settings.profiles[0].options.cq_value, MIN_CQ);

        // A parked slider value is clamped without enabling the attempt.
        settings.profiles[0].options.cq = None;
        settings.profiles[0].options.cq_value = 0;
        settings.tidy();
        assert_eq!(settings.profiles[0].options.cq, None);
        assert_eq!(settings.profiles[0].options.cq_value, MIN_CQ);
    }

    #[test]
    fn fixed_bitrate_and_audio_only_park_cq_without_losing_its_value() {
        for options in [
            EncodeOptions { video_kbps: Some(2500.0), cq: Some(25), ..EncodeOptions::default() },
            EncodeOptions { audio_only: true, cq: Some(25), ..EncodeOptions::default() },
        ] {
            let mut settings =
                Settings { profiles: vec![Profile { name: "Everyday".into(), options }], ..Settings::default() };
            settings.tidy();
            assert_eq!(settings.profiles[0].options.cq, None);
            assert_eq!(settings.profiles[0].options.cq_value, 25);
        }
    }

    #[test]
    fn an_untouched_size_list_follows_discords_tiers() {
        // Discord's server boosts give at most 100 MB (owner, 2026-12-09), not the 500 an earlier list had.
        assert_eq!(DISCORD_SIZES, [20.0, 50.0, 100.0, 1024.0]);
        assert_eq!(Settings::default().sizes, DISCORD_SIZES.to_vec());

        for old in OLD_DEFAULT_SIZES {
            let mut settings = Settings { sizes: old.to_vec(), ..Settings::default() };
            settings.tidy();
            assert_eq!(settings.sizes, DISCORD_SIZES.to_vec());
        }

        // A list the user edited is theirs.
        let mut settings = Settings { sizes: vec![20.0, 50.0, 100.0], ..Settings::default() };
        settings.tidy();
        assert_eq!(settings.sizes, vec![20.0, 50.0, 100.0]);
        let mut settings = Settings { sizes: vec![20.0, 50.0, 500.0], ..Settings::default() };
        settings.tidy();
        assert_eq!(settings.sizes, vec![20.0, 50.0, 500.0]);
    }

    #[test]
    fn a_file_saved_with_a_byte_order_mark_still_loads() {
        // Windows PowerShell 5's Set-Content -Encoding utf8 writes one.
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, "\u{feff}{\"sizes\":[8],\"checkUpdates\":false}").unwrap();
        let store = SettingsStore::open(path.clone());
        assert_eq!(store.get().sizes, vec![8.0]);
        assert!(!store.get().check_updates);
        assert!(path.exists() && !dir.path().join("settings.broken.json").exists());
    }

    #[test]
    fn keep_watching_is_off_in_old_files_and_kept_once_on() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        // A file from before the setting, with a watch set up.
        std::fs::write(&path, r#"{"watch":{"enabled":true,"folder":"C:\\Clips","notify":false}}"#).unwrap();
        let store = SettingsStore::open(path.clone());
        assert!(store.get().watch.enabled && !store.get().watch.notify);
        assert!(!store.get().watch.keep_watching, "closing still quits until the user says otherwise");
        assert!(!store.get().watch.compress, "a watch set up before puts clips on the bench (owner's choice)");

        store.update(|s| s.watch.keep_watching = true).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"keepWatching\": true"), "{text}");
        assert!(SettingsStore::open(path).get().watch.keep_watching);
    }

    #[test]
    fn start_at_sign_in_is_off_in_old_files_and_needs_keep_watching() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, r#"{"watch":{"enabled":true,"keepWatching":true}}"#).unwrap();
        let store = SettingsStore::open(path.clone());
        assert!(!store.get().watch.start_at_sign_in, "off until the user switches it on");

        store.update(|s| s.watch.start_at_sign_in = true).unwrap();
        assert!(std::fs::read_to_string(&path).unwrap().contains("\"startAtSignIn\": true"));
        assert!(SettingsStore::open(path.clone()).get().watch.start_at_sign_in);

        // Switching keep watching off takes the start at sign-in with it.
        store.update(|s| s.watch.keep_watching = false).unwrap();
        assert!(!store.get().watch.start_at_sign_in);
        std::fs::write(&path, r#"{"watch":{"keepWatching":false,"startAtSignIn":true}}"#).unwrap();
        assert!(!SettingsStore::open(path).get().watch.start_at_sign_in, "a hand-edited file is tidied");
    }

    #[test]
    fn round_trips_and_survives_a_damaged_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let store = SettingsStore::open(path.clone());
        store.update(|s| s.sizes.push(250.0)).unwrap();
        assert!(SettingsStore::open(path.clone()).get().sizes.contains(&250.0));

        // Unknown and missing fields are tolerated.
        std::fs::write(&path, r#"{"sizes":[3],"somethingNew":true}"#).unwrap();
        let store = SettingsStore::open(path.clone());
        assert_eq!(store.get().sizes, vec![3.0]);
        assert_eq!(store.get().profiles.len(), 3);
        assert!(store.get().check_updates, "files from before the setting check for updates");

        std::fs::write(&path, "{ not json").unwrap();
        let store = SettingsStore::open(path.clone());
        assert_eq!(store.get(), Settings::default());
        assert!(dir.path().join("settings.broken.json").exists());
    }
}
