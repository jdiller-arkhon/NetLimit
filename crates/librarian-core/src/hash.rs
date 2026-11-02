use crate::error::{IoCtx, Result};
use std::{fs::File, io::Read, path::Path};

/// Full BLAKE3 hash of a file, hex encoded.
pub fn hash_file(path: &Path) -> Result<String> {
    let mut f = File::open(path).ctx(path)?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = f.read(&mut buf).ctx(path)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher.finalize().to_hex().to_string())
}
