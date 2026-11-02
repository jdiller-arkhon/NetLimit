//! Hard exclusions: system folders, game libraries, git repos, cloud
//! placeholders, and user-defined paths.

use std::path::{Component, Path, PathBuf};

const SYSTEM_DIRS: &[&str] = &["windows", "program files", "program files (x86)", "programdata", "$recycle.bin", "system volume information"];
const GAME_DIRS: &[&str] = &["steam", "steamapps", "steamlibrary", "battle.net", "ubisoft", "ubisoft game launcher", "epic games", "riot games", "gog galaxy", "xboxgames"];

fn lower_components(p: &Path) -> Vec<String> {
    p.components()
        .filter_map(|c| match c {
            Component::Normal(s) => Some(s.to_string_lossy().to_lowercase()),
            _ => None,
        })
        .collect()
}

fn norm(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/").trim_end_matches('/').to_lowercase()
}

pub struct Exclusions {
    user: Vec<String>,
}

impl Exclusions {
    pub fn new(user: &[PathBuf]) -> Self {
        Self { user: user.iter().map(|p| norm(p)).collect() }
    }

    /// True if anything under `root`..`path` is excluded. `root` is the
    /// watched folder; the `.git` check walks up to it.
    pub fn is_excluded(&self, root: &Path, path: &Path) -> bool {
        let comps = lower_components(path);
        if comps.iter().any(|c| SYSTEM_DIRS.contains(&c.as_str()) || GAME_DIRS.contains(&c.as_str())) {
            return true;
        }
        let n = norm(path);
        if self.user.iter().any(|u| n == *u || n.starts_with(&format!("{u}/"))) {
            return true;
        }
        let mut dir = if path.is_dir() { Some(path) } else { path.parent() };
        while let Some(d) = dir {
            if d.join(".git").exists() {
                return true;
            }
            if d == root || !d.starts_with(root) {
                break;
            }
            dir = d.parent();
        }
        is_cloud_placeholder(path)
    }
}

/// OneDrive/Dropbox online-only files: reading them triggers a download.
pub fn is_cloud_placeholder(path: &Path) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const OFFLINE: u32 = 0x1000;
        const RECALL_ON_OPEN: u32 = 0x40000;
        const RECALL_ON_DATA_ACCESS: u32 = 0x400000;
        std::fs::symlink_metadata(path)
            .map(|m| m.file_attributes() & (OFFLINE | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS) != 0)
            .unwrap_or(false)
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn excludes_known_dirs_and_git() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path();
        let ex = Exclusions::new(&[root.join("Private")]);
        assert!(ex.is_excluded(root, &root.join("SteamLibrary/game.exe")));
        assert!(ex.is_excluded(root, &root.join("private/x.txt")));
        assert!(!ex.is_excluded(root, &root.join("PrivateNotes.txt")));
        std::fs::create_dir_all(root.join("repo/.git")).unwrap();
        std::fs::write(root.join("repo/a.rs"), "").unwrap();
        assert!(ex.is_excluded(root, &root.join("repo/a.rs")));
        std::fs::write(root.join("b.txt"), "").unwrap();
        assert!(!ex.is_excluded(root, &root.join("b.txt")));
    }
}
