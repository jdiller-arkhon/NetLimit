//! Phase 1 acceptance:
//! 1. A 1,000-file fixture is sorted correctly in dry-run (nothing moves),
//!    then for real.
//! 2. Full undo restores every file with matching hashes.
//! 3. In-progress downloads (.crdownload etc.) are never touched.

use librarian_core::{
    db::{Db, Status, UndoScope},
    engine::{default_rules, Engine},
    hash::hash_file,
    model::Settings,
};
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

const EXTS: &[(&str, &str)] = &[
    ("pdf", "Documents"), ("docx", "Documents"), ("txt", "Documents"), ("xlsx", "Spreadsheets"),
    ("csv", "Spreadsheets"), ("jpg", "Images"), ("png", "Images"), ("mp4", "Video"), ("mp3", "Audio"),
    ("zip", "Archives"), ("7z", "Archives"), ("exe", "Installers"), ("msi", "Installers"), ("py", "Code"),
    ("json", "Code"), ("xyz", ""), // unmatched
];
const TEMP: &[&str] = &["movie.mp4.crdownload", "big.zip.part", "setup.tmp", "data.partial", "~$report.docx"];

fn names(i: usize) -> String {
    let (ext, _) = EXTS[i % EXTS.len()];
    match i % 7 {
        0 => format!("Résumé café ünïcode {i}.{ext}"),
        1 => format!("{}{i}.{ext}", "long-name-".repeat(12)),
        2 => format!("dup.{ext}"), // forces collisions after the first
        3 => format!("CON {i}.{ext}"),
        _ => format!("file_{i}.{ext}"),
    }
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, String> {
    let mut out = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() { stack.push(p) } else { out.insert(p.strip_prefix(root).unwrap().to_path_buf(), hash_file(&p).unwrap()); }
        }
    }
    out
}

#[test]
fn sort_dry_run_then_real_then_full_undo() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("Downloads");
    fs::create_dir_all(&root).unwrap();
    // 1000 files: unicode, very long names, reserved-looking names, and
    // names that collide once dated/renamed.
    let mut written = 0;
    let mut i = 0;
    while written < 1000 {
        let name = names(i);
        let p = root.join(&name);
        i += 1;
        if p.exists() { continue; }
        fs::write(&p, format!("content {i} {}", "x".repeat(i % 300))).unwrap();
        written += 1;
    }
    for t in TEMP {
        fs::write(root.join(t), "in progress").unwrap();
    }
    // Pre-place a file to force a collision with the Installers rule.
    fs::create_dir_all(root.join("Installers")).unwrap();
    fs::write(root.join("Installers/file_11.exe"), "already here").unwrap();

    let before = snapshot(&root);
    let db = Db::open(&tmp.path().join("lib.db")).unwrap();
    db.save_settings(&Settings { stable_secs: 0, ..Default::default() }).unwrap();
    db.add_folder(&root, false).unwrap();
    let engine = Engine::new(db).unwrap();
    for r in default_rules() { engine.save_rule(r).unwrap(); }

    // ---- dry-run: everything planned, nothing moved ----
    let plan = engine.preview().unwrap();
    assert!(plan.actions.iter().all(|a| a.dry_run));
    for a in &plan.actions {
        let cat = a.dest.strip_prefix(&root).unwrap().components().next().unwrap().as_os_str().to_string_lossy().into_owned();
        let ext = a.source.extension().unwrap().to_string_lossy().to_lowercase();
        let expected = EXTS.iter().find(|(e, _)| *e == ext).unwrap().1;
        assert_eq!(cat, expected, "{:?} -> {:?}", a.source, a.dest);
        assert!(!a.source.to_string_lossy().contains(".crdownload"));
    }
    for u in &plan.unmatched { assert_eq!(u.extension().unwrap(), "xyz"); }
    assert_eq!(plan.actions.len() + plan.unmatched.len(), 1000);
    assert!(plan.errors.is_empty(), "{:?}", plan.errors);
    let rep = engine.apply(&plan).unwrap();
    assert_eq!(rep.moved, 0);
    assert_eq!(rep.skipped_dry_run, plan.actions.len());
    assert_eq!(snapshot(&root), before, "dry-run must not change anything");

    // ---- promote rules, run for real ----
    for r in engine.db.rules().unwrap() { engine.db.set_rule_dry_run(r.id, false).unwrap(); }
    let rep = engine.run().unwrap();
    assert!(rep.failed.is_empty(), "{:?}", rep.failed);
    assert_eq!(rep.moved, plan.actions.len());
    let after = snapshot(&root);
    // Every file still exists exactly once (multiset of hashes preserved).
    let mut h1: Vec<_> = before.values().cloned().collect();
    let mut h2: Vec<_> = after.values().cloned().collect();
    h1.sort(); h2.sort();
    assert_eq!(h1, h2, "no file lost or duplicated");
    // Temp files untouched at top level; pre-existing file not overwritten.
    for t in TEMP { assert_eq!(fs::read_to_string(root.join(t)).unwrap(), "in progress"); }
    assert_eq!(fs::read_to_string(root.join("Installers/file_11.exe")).unwrap(), "already here");
    assert!(root.join("Installers/file_11 (2).exe").exists());
    // Every new path fits MAX_PATH and every name is Windows-safe.
    for a in &plan.actions {
        assert!(a.dest.to_string_lossy().encode_utf16().count() <= 259, "{:?}", a.dest);
        let n = a.dest.file_name().unwrap().to_string_lossy();
        assert_eq!(librarian_core::sanitize::component(&n), n, "unsafe name {n}");
    }
    // Rerun is idempotent.
    let again = engine.run().unwrap();
    assert_eq!(again.moved, 0);

    // ---- full undo ----
    let batch = rep.batch_id.clone().unwrap();
    let u = engine.undo(&UndoScope::Batch { id: batch.clone() }).unwrap();
    assert!(u.failed.is_empty(), "{:?}", u.failed);
    assert_eq!(u.restored + u.restored_renamed, rep.moved);
    assert_eq!(u.restored_renamed, 0);
    let restored = snapshot(&root);
    for (p, h) in &before { assert_eq!(restored.get(p), Some(h), "{p:?} not restored"); }
    assert!(engine.db.journal(5000, Some(&batch)).unwrap().iter().all(|e| e.status == Status::Undone));
    // Undoing again is a no-op.
    assert_eq!(engine.undo(&UndoScope::Batch { id: batch }).unwrap().restored, 0);
}

#[test]
fn undo_refuses_modified_file() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("in");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("a.pdf"), "v1").unwrap();
    let db = Db::open_in_memory().unwrap();
    db.save_settings(&Settings { stable_secs: 0, ..Default::default() }).unwrap();
    db.add_folder(&root, false).unwrap();
    let e = Engine::new(db).unwrap();
    let mut r = default_rules().remove(1);
    r.action.rename = None;
    let id = e.save_rule(r).unwrap();
    e.db.set_rule_dry_run(id, false).unwrap();
    let rep = e.run().unwrap();
    assert_eq!(rep.moved, 1);
    let entry = &e.db.journal(1, None).unwrap()[0];
    fs::write(&entry.new_path, "edited after move").unwrap();
    let u = e.undo(&UndoScope::Action { id: entry.id }).unwrap();
    assert_eq!(u.restored, 0);
    assert_eq!(u.failed.len(), 1);
    assert!(entry.new_path.exists() && !root.join("a.pdf").exists());
}

#[test]
fn new_rules_always_start_in_dry_run() {
    let e = Engine::new(Db::open_in_memory().unwrap()).unwrap();
    let mut r = default_rules().remove(0);
    r.dry_run = false;
    let id = e.save_rule(r).unwrap();
    assert!(e.db.rules().unwrap().iter().find(|x| x.id == id).unwrap().dry_run);
}
