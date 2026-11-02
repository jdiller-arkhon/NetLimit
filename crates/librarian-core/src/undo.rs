//! Undo: verify the file at its journaled location still has the journaled
//! hash, then move it back. A changed file is left alone and reported.

use crate::{
    db::{Db, UndoScope},
    error::Result,
    fsops::safe_move,
    hash::hash_file,
    planner::free_name,
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UndoReport {
    pub batch_id: String,
    pub restored: usize,
    /// Restored, but to `name (n).ext` because the original name was taken.
    pub restored_renamed: usize,
    pub failed: Vec<(i64, String)>,
}

pub fn undo(db: &Db, scope: &UndoScope) -> Result<UndoReport> {
    let entries = db.undoable(scope)?;
    let batch = db.create_batch("undo", None)?;
    let mut rep = UndoReport { batch_id: batch.clone(), ..Default::default() };
    for e in entries {
        let fail = |rep: &mut UndoReport, msg: String| -> Result<()> {
            db.mark_undo_failed(e.id, &msg, &batch)?;
            rep.failed.push((e.id, msg));
            Ok(())
        };
        if !e.new_path.is_file() {
            fail(&mut rep, format!("file no longer at {:?}", e.new_path))?;
            continue;
        }
        match hash_file(&e.new_path) {
            Ok(h) if h == e.hash => {}
            Ok(_) => {
                fail(&mut rep, "file changed since it was moved (hash mismatch); left in place".into())?;
                continue;
            }
            Err(err) => {
                fail(&mut rep, err.to_string())?;
                continue;
            }
        }
        let mut target = e.old_path.clone();
        if target.exists() {
            let dir = target.parent().map(|p| p.to_path_buf()).unwrap_or_default();
            let file = target.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
            match free_name(&dir, &file, &HashSet::new()) {
                Some(t) => target = t,
                None => {
                    fail(&mut rep, "original location occupied and no free name".into())?;
                    continue;
                }
            }
        }
        match safe_move(&e.new_path, &target, Some(&e.hash)) {
            Ok(()) => {
                db.mark_undone(e.id, &target, &batch)?;
                if target == e.old_path { rep.restored += 1 } else { rep.restored_renamed += 1 }
            }
            Err(err) => fail(&mut rep, err.to_string())?,
        }
    }
    Ok(rep)
}
