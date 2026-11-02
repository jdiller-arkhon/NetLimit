//! High-level facade used by the app shell and tests.

use crate::{
    db::{Db, UndoScope},
    error::Result,
    exclusions::Exclusions,
    executor::{self, ApplyReport},
    model::{Candidate, Conditions, Rule, RuleAction, Settings, WatchedFolder},
    planner::{self, Plan},
    readiness::{is_ready_now, is_temp_name},
    rules::{compile_all, CompiledRule},
    source,
    undo::{self, UndoReport},
};
use chrono::{DateTime, Utc};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

pub struct Engine {
    pub db: Db,
}

impl Engine {
    pub fn new(db: Db) -> Result<Self> {
        let e = Self { db };
        executor::reconcile_pending(&e.db)?;
        Ok(e)
    }

    pub fn settings(&self) -> Result<Settings> {
        self.db.settings()
    }

    fn compiled_rules(&self) -> Result<Vec<CompiledRule>> {
        compile_all(self.db.rules()?)
    }

    /// Validate then save; new rules always start in dry-run.
    pub fn save_rule(&self, mut rule: Rule) -> Result<i64> {
        if rule.id <= 0 {
            rule.dry_run = true;
        }
        CompiledRule::compile(rule.clone())?;
        self.db.save_rule(&rule)
    }

    fn build_candidate(folder: &WatchedFolder, path: &Path) -> Option<Candidate> {
        let md = fs::metadata(path).ok()?;
        let modified: DateTime<Utc> = md.modified().ok()?.into();
        Some(Candidate {
            path: path.to_path_buf(),
            folder_id: folder.id,
            folder_root: folder.path.clone(),
            size: md.len(),
            modified,
            created: md.created().ok().map(Into::into),
            source: source::read_zone(path).and_then(|z| z.host()),
        })
    }

    /// Files in a watched folder that are safe to act on right now.
    pub fn scan_folder(&self, folder: &WatchedFolder, settings: &Settings) -> Vec<Candidate> {
        let ex = Exclusions::new(&settings.excluded_paths);
        let stable = Duration::from_secs(settings.stable_secs);
        let mut out = Vec::new();
        if ex.is_excluded(&folder.path, &folder.path) {
            return out;
        }
        let mut stack = vec![folder.path.clone()];
        while let Some(dir) = stack.pop() {
            let Ok(rd) = fs::read_dir(&dir) else { continue };
            let mut entries: Vec<_> = rd.flatten().collect();
            entries.sort_by_key(|e| e.file_name());
            for ent in entries {
                let p = ent.path();
                let Ok(ft) = ent.file_type() else { continue };
                if ft.is_symlink() {
                    continue;
                }
                if ft.is_dir() {
                    if folder.recursive && !ex.is_excluded(&folder.path, &p) {
                        stack.push(p);
                    }
                    continue;
                }
                if is_temp_name(&p) || ex.is_excluded(&folder.path, &p) || !is_ready_now(&p, stable) {
                    continue;
                }
                if let Some(c) = Self::build_candidate(folder, &p) {
                    out.push(c);
                }
            }
        }
        out
    }

    pub fn candidates(&self) -> Result<Vec<Candidate>> {
        let s = self.settings()?;
        Ok(self.db.folders()?.iter().filter(|f| f.enabled).flat_map(|f| self.scan_folder(f, &s)).collect())
    }

    /// Candidates for specific paths (from the watcher, already stable).
    pub fn candidates_for(&self, paths: &[PathBuf]) -> Result<Vec<Candidate>> {
        let s = self.settings()?;
        let ex = Exclusions::new(&s.excluded_paths);
        let folders: Vec<_> = self.db.folders()?.into_iter().filter(|f| f.enabled).collect();
        let mut out = Vec::new();
        for p in paths {
            let Some(f) = folders
                .iter()
                .filter(|f| p.starts_with(&f.path) && (f.recursive || p.parent() == Some(f.path.as_path())))
                .max_by_key(|f| f.path.as_os_str().len())
            else {
                continue;
            };
            if is_temp_name(p) || ex.is_excluded(&f.path, p) || !p.is_file() {
                continue;
            }
            out.extend(Self::build_candidate(f, p));
        }
        Ok(out)
    }

    pub fn plan_for(&self, candidates: &[Candidate]) -> Result<Plan> {
        Ok(planner::plan(candidates, &self.compiled_rules()?, Utc::now()))
    }

    /// Full preview across all enabled folders. Touches nothing.
    pub fn preview(&self) -> Result<Plan> {
        self.plan_for(&self.candidates()?)
    }

    /// Execute non-dry-run actions of a plan.
    pub fn apply(&self, plan: &Plan) -> Result<ApplyReport> {
        if self.settings()?.paused {
            return Ok(ApplyReport::default());
        }
        executor::execute(&self.db, plan, None)
    }

    /// Plan fresh and apply in one step.
    pub fn run(&self) -> Result<ApplyReport> {
        let plan = self.preview()?;
        self.apply(&plan)
    }

    pub fn undo(&self, scope: &UndoScope) -> Result<UndoReport> {
        undo::undo(&self.db, scope)
    }
}

/// Starter rules. All begin in dry-run so the first run is a preview.
pub fn default_rules() -> Vec<Rule> {
    let r = |priority, name: &str, exts: &[&str], dest: &str, rename: Option<&str>| Rule {
        id: 0,
        name: name.into(),
        enabled: true,
        priority,
        folder_id: None,
        dry_run: true,
        conditions: Conditions { extensions: exts.iter().map(|s| s.to_string()).collect(), ..Default::default() },
        action: RuleAction { dest_dir: dest.into(), rename: rename.map(Into::into) },
    };
    vec![
        r(10, "Installers", &["exe", "msi", "msix", "appx"], "Installers", None),
        r(20, "Documents", &["pdf", "doc", "docx", "odt", "rtf", "txt", "md"], "Documents/{mdate:yyyy}", Some("{mdate:yyyy-MM-dd}_{name}.{ext}")),
        r(30, "Spreadsheets", &["xls", "xlsx", "csv", "ods"], "Spreadsheets/{mdate:yyyy}", None),
        r(40, "Images", &["jpg", "jpeg", "png", "gif", "webp", "heic", "bmp", "svg"], "Images/{mdate:yyyy-MM}", None),
        r(50, "Video", &["mp4", "mkv", "mov", "avi", "webm"], "Video", None),
        r(60, "Audio", &["mp3", "flac", "wav", "m4a", "ogg"], "Audio", None),
        r(70, "Archives", &["zip", "7z", "rar", "tar", "gz", "xz"], "Archives", None),
        r(80, "Code", &["py", "js", "ts", "rs", "json", "yaml", "yml", "ps1", "sh"], "Code", None),
    ]
}
