//! Decides when a file is safe to touch: not a temp/partial download, size
//! and mtime stable for N seconds, and openable with exclusive access.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};

const TEMP_EXTS: &[&str] = &["crdownload", "part", "tmp", "partial", "download", "opdownload", "!ut", "aria2"];

/// In-progress download / office lock / temp file names are never touched.
pub fn is_temp_name(path: &Path) -> bool {
    let Some(name) = path.file_name().map(|n| n.to_string_lossy().to_lowercase()) else { return true };
    if name.starts_with("~$") || name.starts_with(".~lock.") || name.ends_with(".librarian-partial") {
        return true;
    }
    let ext = crate::sanitize::split_name(&name).1;
    TEMP_EXTS.contains(&ext)
}

/// Can we open the file with no sharing (Windows) / at all (elsewhere)?
pub fn can_open_exclusive(path: &Path) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        fs::OpenOptions::new().read(true).share_mode(0).open(path).is_ok()
    }
    #[cfg(not(windows))]
    {
        fs::OpenOptions::new().read(true).open(path).is_ok()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Safe to act on now.
    Ready,
    /// Still changing, locked, or in backoff; check again later.
    Waiting,
    /// Gone, a directory, or a temp file: stop tracking.
    Drop,
}

struct Entry {
    size: u64,
    mtime: Option<SystemTime>,
    stable_since: Instant,
    next_check: Instant,
    backoff: Duration,
}

/// Tracks files reported by the watcher until they are ready.
pub struct Tracker {
    stable_for: Duration,
    max_backoff: Duration,
    entries: HashMap<PathBuf, Entry>,
    /// Overridable for tests (lets them simulate locks on Linux).
    pub lock_probe: fn(&Path) -> bool,
}

impl Tracker {
    pub fn new(stable_for: Duration, max_backoff: Duration) -> Self {
        Self { stable_for, max_backoff, entries: HashMap::new(), lock_probe: can_open_exclusive }
    }

    pub fn observe(&mut self, path: PathBuf, now: Instant) {
        if is_temp_name(&path) {
            return;
        }
        self.entries.entry(path).or_insert(Entry {
            size: u64::MAX,
            mtime: None,
            stable_since: now,
            next_check: now,
            backoff: Duration::from_secs(1),
        });
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Evaluate all tracked files; returns those that became ready (and
    /// stops tracking them).
    pub fn poll(&mut self, now: Instant) -> Vec<PathBuf> {
        let mut ready = Vec::new();
        let paths: Vec<PathBuf> = self.entries.keys().cloned().collect();
        for p in paths {
            match self.check(&p, now) {
                State::Ready => {
                    self.entries.remove(&p);
                    ready.push(p);
                }
                State::Drop => {
                    self.entries.remove(&p);
                }
                State::Waiting => {}
            }
        }
        ready
    }

    fn check(&mut self, path: &Path, now: Instant) -> State {
        let probe = self.lock_probe;
        let (stable_for, max_backoff) = (self.stable_for, self.max_backoff);
        let e = self.entries.get_mut(path).expect("tracked");
        if now < e.next_check {
            return State::Waiting;
        }
        let Ok(md) = fs::symlink_metadata(path) else { return State::Drop };
        if !md.is_file() {
            return State::Drop;
        }
        let mtime = md.modified().ok();
        if md.len() != e.size || mtime != e.mtime {
            e.size = md.len();
            e.mtime = mtime;
            e.stable_since = now;
            return State::Waiting;
        }
        if now.duration_since(e.stable_since) < stable_for {
            return State::Waiting;
        }
        if probe(path) {
            State::Ready
        } else {
            e.next_check = now + e.backoff;
            e.backoff = (e.backoff * 2).min(max_backoff);
            State::Waiting
        }
    }
}

/// One-shot check used by full scans: not temp, unchanged for `stable_for`
/// based on mtime, and exclusively openable.
pub fn is_ready_now(path: &Path, stable_for: Duration) -> bool {
    if is_temp_name(path) {
        return false;
    }
    let Ok(md) = fs::symlink_metadata(path) else { return false };
    if !md.is_file() {
        return false;
    }
    let age = md.modified().ok().and_then(|m| SystemTime::now().duration_since(m).ok()).unwrap_or_default();
    age >= stable_for && can_open_exclusive(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temp_names() {
        for n in ["a.crdownload", "B.PART", "x.tmp", "y.partial", "~$doc.docx", "z.librarian-partial"] {
            assert!(is_temp_name(Path::new(n)), "{n}");
        }
        assert!(!is_temp_name(Path::new("report.pdf")));
        assert!(!is_temp_name(Path::new("partial-report.pdf")));
    }

    #[test]
    fn waits_for_stability_then_lock() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("a.bin");
        fs::write(&f, b"1").unwrap();
        let mut t = Tracker::new(Duration::from_secs(10), Duration::from_secs(60));
        t.lock_probe = |_| false;
        let t0 = Instant::now();
        t.observe(f.clone(), t0);
        assert!(t.poll(t0).is_empty()); // first sighting
        assert!(t.poll(t0 + Duration::from_secs(5)).is_empty()); // not stable long enough
        fs::write(&f, b"12").unwrap(); // grows: resets the clock
        assert!(t.poll(t0 + Duration::from_secs(11)).is_empty());
        assert!(t.poll(t0 + Duration::from_secs(20)).is_empty()); // only 9s stable
        assert!(t.poll(t0 + Duration::from_secs(22)).is_empty()); // stable but locked -> backoff
        t.lock_probe = |_| true;
        assert!(t.poll(t0 + Duration::from_secs(22) + Duration::from_millis(500)).is_empty()); // in backoff
        assert_eq!(t.poll(t0 + Duration::from_secs(24)), vec![f]);
        assert!(t.is_empty());
    }

    #[test]
    fn never_tracks_temp_files() {
        let mut t = Tracker::new(Duration::ZERO, Duration::from_secs(1));
        t.observe(PathBuf::from("x.crdownload"), Instant::now());
        assert!(t.is_empty());
    }
}
