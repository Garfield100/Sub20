//! A record of finished compressions.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::job::{JobResult, Origin};
use crate::settings::write_atomic;

/// Entries beyond this are dropped, oldest first.
const LIMIT: usize = 1000;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: String,
    /// Unix time the job finished.
    pub finished_at: u64,
    pub input: PathBuf,
    pub trimmed: bool,
    #[serde(default)]
    pub origin: Origin,
    pub result: JobResult,
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub struct History {
    path: PathBuf,
    entries: Mutex<Vec<Entry>>,
}

impl History {
    /// Loads the history, starting empty when the file is missing or damaged.
    /// A damaged file is kept beside it as `history.broken.json`, as settings
    /// do, so the next save doesn't write over what it held.
    pub fn open(path: PathBuf) -> History {
        let entries = match crate::settings::read_json(&path) {
            Ok(text) => serde_json::from_str::<Vec<Entry>>(&text).unwrap_or_else(|e| {
                log::warn!("history file is damaged ({e}); starting empty");
                let _ = std::fs::rename(&path, path.with_extension("broken.json"));
                Vec::new()
            }),
            Err(_) => Vec::new(),
        };
        History { path, entries: Mutex::new(entries) }
    }

    fn save(&self, entries: &[Entry]) -> Result<()> {
        let text = serde_json::to_string(entries).map_err(|e| Error::Json { what: "history".into(), source: e })?;
        write_atomic(&self.path, &text)
    }

    /// Newest first.
    pub fn list(&self) -> Vec<Entry> {
        let mut entries = self.entries.lock().expect("history lock").clone();
        entries.reverse();
        entries
    }

    pub fn add(&self, entry: Entry) -> Result<()> {
        let mut entries = self.entries.lock().expect("history lock");
        entries.push(entry);
        let extra = entries.len().saturating_sub(LIMIT);
        entries.drain(..extra);
        self.save(&entries)
    }

    /// Points entries for a file that was renamed at its new name.
    pub fn retarget(&self, from: &Path, to: &Path) -> Result<()> {
        let mut entries = self.entries.lock().expect("history lock");
        let mut changed = false;
        for entry in entries.iter_mut().filter(|e| e.result.output == from) {
            entry.result.output = to.to_path_buf();
            changed = true;
        }
        if changed {
            self.save(&entries)
        } else {
            Ok(())
        }
    }

    /// Points entries for a result that was cut shorter at the cut file.
    pub fn cut(&self, from: &Path, cut: &crate::cut::Cut) -> Result<()> {
        let mut entries = self.entries.lock().expect("history lock");
        let mut changed = false;
        for entry in entries.iter_mut().filter(|e| e.result.output == from) {
            entry.result.output = cut.output.clone();
            entry.result.size_bytes = cut.size_bytes;
            entry.result.duration = cut.duration;
            entry.result.short_of = None;
            entry.result.stopped = None;
            entry.trimmed = true;
            changed = true;
        }
        if changed {
            self.save(&entries)
        } else {
            Ok(())
        }
    }

    pub fn remove(&self, id: &str) -> Result<()> {
        let mut entries = self.entries.lock().expect("history lock");
        entries.retain(|e| e.id != id);
        self.save(&entries)
    }

    pub fn clear(&self) -> Result<()> {
        let mut entries = self.entries.lock().expect("history lock");
        entries.clear();
        self.save(&entries)
    }

    /// Drops entries older than `days`. Zero keeps everything.
    pub fn prune(&self, days: u32) -> Result<usize> {
        if days == 0 {
            return Ok(0);
        }
        let cutoff = now().saturating_sub(u64::from(days) * 86_400);
        let mut entries = self.entries.lock().expect("history lock");
        let before = entries.len();
        entries.retain(|e| e.finished_at >= cutoff);
        let dropped = before - entries.len();
        if dropped > 0 {
            self.save(&entries)?;
        }
        Ok(dropped)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, finished_at: u64) -> Entry {
        Entry {
            id: id.into(),
            finished_at,
            input: PathBuf::from("/videos/clip.mov"),
            trimmed: false,
            origin: Origin::Manual,
            result: JobResult {
                output: PathBuf::from("/videos/clip-10mb.mp4"),
                size_bytes: 10_000_000,
                original_bytes: 80_000_000,
                duration: 30.0,
                width: 1280,
                height: 720,
                video_kbps: 2500,
                audio_kbps: 128,
                encoder: "libx264".into(),
                hardware: false,
                fell_back_from: None,
                attempts: 1,
                elapsed_seconds: 12.0,
                target_mb: Some(10.0),
                replaced_original: false,
                short_of: None,
                stopped: None,
            },
        }
    }

    #[test]
    fn add_list_remove_prune_persist() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.json");
        let history = History::open(path.clone());
        history.add(entry("old", now() - 10 * 86_400)).unwrap();
        history.add(entry("new", now())).unwrap();
        assert_eq!(history.list().iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), ["new", "old"]);

        let reopened = History::open(path);
        assert_eq!(reopened.list().len(), 2);
        assert_eq!(reopened.prune(0).unwrap(), 0);
        assert_eq!(reopened.prune(7).unwrap(), 1);
        assert_eq!(reopened.list()[0].id, "new");
        reopened.remove("new").unwrap();
        assert!(reopened.list().is_empty());
    }

    fn with_output(id: &str, output: &str) -> Entry {
        let mut e = entry(id, now());
        e.result.output = PathBuf::from(output);
        e
    }

    #[test]
    fn a_cut_points_only_its_own_entries_at_the_cut_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.json");
        let history = History::open(path.clone());
        history.add(with_output("a", "/videos/a-20mb.mp4")).unwrap();
        history.add(with_output("b", "/videos/b-20mb.mp4")).unwrap();
        let cut = crate::cut::Cut {
            // Both kept (the bin refused), so the cut took a free name beside it.
            output: PathBuf::from("/videos/a-20mb-2.mp4"),
            size_bytes: 4_000_000,
            duration: 12.5,
            start: 3.0,
            note: Some("the bin refused".into()),
        };
        history.cut(Path::new("/videos/a-20mb.mp4"), &cut).unwrap();

        // Saved, so it holds after a restart.
        let reopened = History::open(path);
        let a = reopened.list().into_iter().find(|e| e.id == "a").unwrap();
        assert_eq!(a.result.output, PathBuf::from("/videos/a-20mb-2.mp4"));
        assert_eq!((a.result.size_bytes, a.result.duration, a.trimmed), (4_000_000, 12.5, true));
        let b = reopened.list().into_iter().find(|e| e.id == "b").unwrap();
        assert_eq!(b.result, with_output("b", "/videos/b-20mb.mp4").result);
        assert!(!b.trimmed);

        // A file no entry names changes nothing.
        let before = reopened.list();
        reopened.cut(Path::new("/videos/elsewhere.mp4"), &cut).unwrap();
        assert_eq!(reopened.list(), before);
    }

    #[test]
    fn a_rename_follows_the_file_and_survives_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.json");
        let history = History::open(path.clone());
        history.add(with_output("a", "/videos/a-20mb.mp4")).unwrap();
        history.retarget(Path::new("/videos/a-20mb.mp4"), Path::new("/videos/the play.mp4")).unwrap();
        assert_eq!(History::open(path).list()[0].result.output, PathBuf::from("/videos/the play.mp4"));
    }

    #[test]
    fn a_damaged_file_is_kept_aside_and_clear_is_saved() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.json");
        let damaged = "[{\"id\": broken";
        std::fs::write(&path, damaged).unwrap();
        let history = History::open(path.clone());
        assert!(history.list().is_empty());
        // Kept as it was, so a newer Sub20's history read by an older one isn't lost on the next save.
        let broken = dir.path().join("history.broken.json");
        assert_eq!(std::fs::read_to_string(&broken).unwrap(), damaged);

        history.add(entry("a", now())).unwrap();
        history.clear().unwrap();
        assert!(History::open(path).list().is_empty());
    }
}
