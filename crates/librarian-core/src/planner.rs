//! Turns candidates + rules into a concrete, collision-free move plan.
//! Planning never touches the disk except to check for existing names.

use crate::{
    model::Candidate,
    rules::{first_match, CompiledRule},
    sanitize,
    template::Vars,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    path::{Component, Path, PathBuf},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlannedAction {
    pub source: PathBuf,
    pub dest: PathBuf,
    pub rule_id: i64,
    pub rule_name: String,
    /// The rule is still in dry-run: preview only.
    pub dry_run: bool,
    pub size: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Plan {
    pub actions: Vec<PlannedAction>,
    /// Files no rule matched.
    pub unmatched: Vec<PathBuf>,
    /// Files already where their rule would put them.
    pub already_placed: usize,
    /// Files whose destination couldn't be built (e.g. path too long).
    pub errors: Vec<(PathBuf, String)>,
}

/// Case-insensitive key: NTFS treats names case-insensitively.
fn key(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/").to_lowercase()
}

/// Resolve a rendered directory template to a sanitized absolute path.
pub fn resolve_dir(root: &Path, rendered: &str) -> PathBuf {
    let normalized = rendered.replace('\\', "/");
    let as_path = Path::new(&normalized);
    let (mut out, rest): (PathBuf, Vec<Component>) = if as_path.has_root() || as_path.is_absolute() || looks_like_drive(&normalized) {
        let mut base = PathBuf::new();
        let mut rest = Vec::new();
        for c in as_path.components() {
            match c {
                Component::Prefix(_) | Component::RootDir if rest.is_empty() => base.push(c.as_os_str()),
                other => rest.push(other),
            }
        }
        // On non-Windows hosts "C:/x" parses as a relative "C:" component.
        if base.as_os_str().is_empty() && looks_like_drive(&normalized) {
            base.push(&normalized[..3]);
            rest = Path::new(&normalized[3..]).components().collect();
        }
        (base, rest)
    } else {
        (root.to_path_buf(), as_path.components().collect())
    };
    for c in rest {
        if let Component::Normal(s) = c {
            out.push(sanitize::component(&s.to_string_lossy()));
        }
        // `.`, `..` and stray roots are dropped: templates can't escape upward.
    }
    out
}

fn looks_like_drive(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'/'
}

/// First free `dir/stem (n).ext` not on disk and not already claimed.
pub fn free_name(dir: &Path, file: &str, claimed: &HashSet<String>) -> Option<PathBuf> {
    let (stem, ext) = sanitize::split_name(file);
    let dir_len = sanitize::utf16_len(&dir.to_string_lossy());
    for n in 1..10_000u32 {
        let suffix = if n == 1 { String::new() } else { format!(" ({n})") };
        let name = sanitize::fit_name(dir_len, stem, ext, &suffix)?;
        let p = dir.join(name);
        if !claimed.contains(&key(&p)) && std::fs::symlink_metadata(&p).is_err() {
            return Some(p);
        }
    }
    None
}

pub fn plan(candidates: &[Candidate], rules: &[CompiledRule], now: DateTime<Utc>) -> Plan {
    let mut plan = Plan::default();
    let mut claimed = HashSet::new();
    for c in candidates {
        let Some(rule) = first_match(rules, c, now) else {
            plan.unmatched.push(c.path.clone());
            continue;
        };
        let file = c.path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let (stem, ext) = sanitize::split_name(&file);
        let vars = Vars {
            name: stem,
            title: stem,
            ext,
            category: &rule.rule.name,
            source: c.source.as_deref(),
            modified: c.modified,
            created: c.created,
            now,
        };
        let dir = resolve_dir(&c.folder_root, &rule.dest_dir.render(&vars));
        let name = match &rule.rename {
            Some(t) => sanitize::component(&t.render(&vars)),
            None => sanitize::component(&file),
        };
        // Already in place (same dir, same name): nothing to do.
        if key(&dir.join(&name)) == key(&c.path) {
            plan.already_placed += 1;
            continue;
        }
        match free_name(&dir, &name, &claimed) {
            Some(dest) if key(&dest) == key(&c.path) => plan.already_placed += 1,
            Some(dest) => {
                claimed.insert(key(&dest));
                plan.actions.push(PlannedAction {
                    source: c.path.clone(),
                    dest,
                    rule_id: rule.rule.id,
                    rule_name: rule.rule.name.clone(),
                    dry_run: rule.rule.dry_run,
                    size: c.size,
                });
            }
            None => plan.errors.push((c.path.clone(), "destination path too long".into())),
        }
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resolves_relative_and_blocks_traversal() {
        let root = Path::new("/r");
        assert_eq!(resolve_dir(root, "Docs/2026"), PathBuf::from("/r/Docs/2026"));
        assert_eq!(resolve_dir(root, "../../etc"), PathBuf::from("/r/etc"));
        assert_eq!(resolve_dir(root, "a\\b:c"), PathBuf::from("/r/a/b_c"));
        assert_eq!(resolve_dir(root, "/abs/x"), PathBuf::from("/abs/x"));
    }
}
