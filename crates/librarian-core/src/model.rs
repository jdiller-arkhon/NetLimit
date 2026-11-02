use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WatchedFolder {
    pub id: i64,
    pub path: PathBuf,
    pub enabled: bool,
    /// Default false: only top-level files are organized, so sorted
    /// subfolders are never re-processed.
    pub recursive: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Conditions {
    /// Lowercase extensions without the dot. Empty = any extension.
    pub extensions: Vec<String>,
    /// Regex matched against the full file name.
    pub name_regex: Option<String>,
    pub min_size: Option<u64>,
    pub max_size: Option<u64>,
    /// Only match files whose last modification is at least this old.
    pub min_age_secs: Option<u64>,
    /// Substring matched (case-insensitive) against the download source host.
    pub source_contains: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RuleAction {
    /// Destination directory template. Relative paths resolve against the
    /// watched folder the file came from. Example: `Documents/{mdate:yyyy}`.
    pub dest_dir: String,
    /// Optional file name template, e.g. `{mdate:yyyy-MM-dd}_{name}.{ext}`.
    /// `None` keeps the original name.
    pub rename: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Rule {
    pub id: i64,
    pub name: String,
    pub enabled: bool,
    /// Lower runs first. First matching rule wins.
    pub priority: i32,
    /// Restrict to one watched folder; `None` applies to all.
    pub folder_id: Option<i64>,
    /// New rules start in dry-run: planned actions are previewed only until
    /// the user promotes the rule.
    pub dry_run: bool,
    pub conditions: Conditions,
    pub action: RuleAction,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    /// Seconds a file's size/mtime must be unchanged before acting.
    pub stable_secs: u64,
    /// Max backoff between retries for locked files.
    pub max_backoff_secs: u64,
    /// User-defined excluded paths (prefix match, case-insensitive).
    pub excluded_paths: Vec<PathBuf>,
    pub paused: bool,
    /// Worker threads for hashing (0 = auto).
    pub worker_threads: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Self { stable_secs: 10, max_backoff_secs: 300, excluded_paths: vec![], paused: false, worker_threads: 0 }
    }
}

/// A file discovered in a watched folder, with the metadata rules can use.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Candidate {
    pub path: PathBuf,
    pub folder_id: i64,
    pub folder_root: PathBuf,
    pub size: u64,
    pub modified: DateTime<Utc>,
    pub created: Option<DateTime<Utc>>,
    /// Host of the download URL from the Zone.Identifier stream.
    pub source: Option<String>,
}
