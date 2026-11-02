//! Executes a plan. For every move: hash, journal (pending), move with
//! no-overwrite, journal (done/failed). Dry-run actions are never executed.

use crate::{
    db::{Db, Status},
    error::{Error, Result},
    fsops::safe_move,
    hash::hash_file,
    planner::{free_name, Plan},
    readiness::is_temp_name,
};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::PathBuf};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ApplyReport {
    pub batch_id: Option<String>,
    pub moved: usize,
    pub skipped_dry_run: usize,
    pub skipped_missing: usize,
    pub failed: Vec<(PathBuf, String)>,
}

pub fn execute(db: &Db, plan: &Plan, note: Option<&str>) -> Result<ApplyReport> {
    let mut rep = ApplyReport::default();
    let live: Vec<_> = plan.actions.iter().filter(|a| !a.dry_run).collect();
    rep.skipped_dry_run = plan.actions.len() - live.len();
    if live.is_empty() {
        return Ok(rep);
    }
    let batch = db.create_batch("organize", note)?;
    rep.batch_id = Some(batch.clone());
    let claimed = HashSet::new();
    for a in live {
        // The world may have changed since planning.
        let Ok(md) = std::fs::symlink_metadata(&a.source) else {
            rep.skipped_missing += 1;
            continue;
        };
        if !md.is_file() || is_temp_name(&a.source) {
            rep.skipped_missing += 1;
            continue;
        }
        let hash = match hash_file(&a.source) {
            Ok(h) => h,
            Err(e) => {
                rep.failed.push((a.source.clone(), e.to_string()));
                continue;
            }
        };
        let mut dest = a.dest.clone();
        if dest.exists() {
            let (dir, file) = (dest.parent().unwrap().to_path_buf(), dest.file_name().unwrap().to_string_lossy().into_owned());
            match free_name(&dir, &file, &claimed) {
                Some(d) => dest = d,
                None => {
                    rep.failed.push((a.source.clone(), "no free destination name".into()));
                    continue;
                }
            }
        }
        let id = db.journal_begin(&batch, Some(a.rule_id), &a.source, &dest, &hash, md.len())?;
        match safe_move(&a.source, &dest, Some(&hash)) {
            Ok(()) => {
                db.journal_finish(id, Status::Done, None)?;
                rep.moved += 1;
            }
            Err(e) => {
                db.journal_finish(id, Status::Failed, Some(&e.to_string()))?;
                rep.failed.push((a.source.clone(), e.to_string()));
            }
        }
    }
    Ok(rep)
}

/// Reconcile rows left `pending` by a crash or power loss.
pub fn reconcile_pending(db: &Db) -> Result<usize> {
    let rows = db.pending()?;
    for r in &rows {
        let (old, new) = (r.old_path.exists(), r.new_path.exists());
        let ok_new = new && hash_file(&r.new_path).map(|h| h == r.hash).unwrap_or(false);
        if !old && ok_new {
            db.journal_finish(r.id, Status::Done, None)?;
        } else {
            let why = match (old, new) {
                (true, false) => "interrupted before move".to_string(),
                (true, true) => "interrupted: both paths exist; left untouched".to_string(),
                _ => Error::NotFound(format!("{:?}", r.new_path)).to_string(),
            };
            db.journal_finish(r.id, Status::Failed, Some(&why))?;
        }
    }
    Ok(rows.len())
}
