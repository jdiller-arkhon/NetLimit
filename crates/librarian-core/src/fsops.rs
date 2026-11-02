//! Moves that never overwrite. Same-volume moves are atomic renames;
//! cross-volume moves copy to a temp name, fsync, verify the BLAKE3 hash,
//! publish without replace, and only then remove the source.

use crate::{
    error::{Error, IoCtx, Result},
    hash::hash_file,
};
use std::{fs, io, path::Path};

/// Move `src` to `dst`. Fails with `DestinationExists` instead of
/// replacing. `expected_hash`, when given, is verified on cross-volume copies.
pub fn safe_move(src: &Path, dst: &Path, expected_hash: Option<&str>) -> Result<()> {
    if dst.exists() {
        return Err(Error::DestinationExists(dst.to_path_buf()));
    }
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent).ctx(parent)?;
    }
    match rename_noreplace(src, dst) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Err(Error::DestinationExists(dst.to_path_buf())),
        Err(e) if is_cross_device(&e) => copy_verify_remove(src, dst, expected_hash),
        Err(e) => Err(Error::io(src, e)),
    }
}

#[cfg(windows)]
fn rename_noreplace(src: &Path, dst: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_WRITE_THROUGH};
    let w = |p: &Path| p.as_os_str().encode_wide().chain(Some(0)).collect::<Vec<u16>>();
    let (s, d) = (w(src), w(dst));
    // No MOVEFILE_REPLACE_EXISTING and no MOVEFILE_COPY_ALLOWED: fails if the
    // destination exists, and cross-volume falls through to our verified copy.
    let ok = unsafe { MoveFileExW(s.as_ptr(), d.as_ptr(), MOVEFILE_WRITE_THROUGH) };
    if ok != 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

#[cfg(not(windows))]
fn rename_noreplace(src: &Path, dst: &Path) -> io::Result<()> {
    // link() fails with EEXIST if dst exists, giving no-replace semantics.
    fs::hard_link(src, dst)?;
    if let Err(e) = fs::remove_file(src) {
        let _ = fs::remove_file(dst);
        return Err(e);
    }
    Ok(())
}

fn is_cross_device(e: &io::Error) -> bool {
    #[cfg(windows)]
    {
        e.raw_os_error() == Some(17) // ERROR_NOT_SAME_DEVICE
    }
    #[cfg(not(windows))]
    {
        e.raw_os_error() == Some(18) // EXDEV
    }
}

fn copy_verify_remove(src: &Path, dst: &Path, expected: Option<&str>) -> Result<()> {
    let expected = match expected {
        Some(h) => h.to_string(),
        None => hash_file(src)?,
    };
    let tmp = dst.with_file_name(format!(
        "{}.librarian-partial",
        dst.file_name().map(|n| n.to_string_lossy()).unwrap_or_default()
    ));
    let result = (|| -> Result<()> {
        let mut out = fs::OpenOptions::new().write(true).create_new(true).open(&tmp).ctx(&tmp)?;
        let mut inp = fs::File::open(src).ctx(src)?;
        io::copy(&mut inp, &mut out).ctx(&tmp)?;
        out.sync_all().ctx(&tmp)?;
        drop(out);
        let actual = hash_file(&tmp)?;
        if actual != expected {
            return Err(Error::HashMismatch { path: tmp.clone(), expected: expected.clone(), actual });
        }
        rename_noreplace(&tmp, dst).map_err(|e| {
            if e.kind() == io::ErrorKind::AlreadyExists { Error::DestinationExists(dst.to_path_buf()) } else { Error::io(dst, e) }
        })
    })();
    if result.is_err() {
        // Only our own partial copy is removed; the source is untouched.
        let _ = fs::remove_file(&tmp);
        return result;
    }
    fs::remove_file(src).ctx(src)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn never_overwrites() {
        let d = tempfile::tempdir().unwrap();
        let (a, b) = (d.path().join("a"), d.path().join("sub/b"));
        fs::write(&a, "A").unwrap();
        safe_move(&a, &b, None).unwrap();
        assert!(!a.exists());
        fs::write(&a, "A2").unwrap();
        assert!(matches!(safe_move(&a, &b, None), Err(Error::DestinationExists(_))));
        assert_eq!(fs::read_to_string(&b).unwrap(), "A");
        assert_eq!(fs::read_to_string(&a).unwrap(), "A2");
    }

    #[test]
    fn copy_path_verifies() {
        let d = tempfile::tempdir().unwrap();
        let (a, b) = (d.path().join("a"), d.path().join("b"));
        fs::write(&a, "data").unwrap();
        assert!(matches!(copy_verify_remove(&a, &b, Some("bogus")), Err(Error::HashMismatch { .. })));
        assert!(a.exists() && !b.exists());
        copy_verify_remove(&a, &b, None).unwrap();
        assert!(!a.exists() && b.exists());
    }
}
