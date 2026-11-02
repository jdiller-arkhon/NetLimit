use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("io error on {path:?}: {source}")]
    Io { path: PathBuf, #[source] source: std::io::Error },
    #[error("database error: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid template: {0}")]
    Template(String),
    #[error("invalid rule: {0}")]
    Rule(String),
    #[error("destination already exists: {0:?}")]
    DestinationExists(PathBuf),
    #[error("hash mismatch for {path:?}: expected {expected}, found {actual}")]
    HashMismatch { path: PathBuf, expected: String, actual: String },
    #[error("not found: {0}")]
    NotFound(String),
}

impl Error {
    pub fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Error::Io { path: path.into(), source }
    }
}

pub type Result<T> = std::result::Result<T, Error>;

/// Attach a path to io errors: `fs::metadata(p).ctx(p)?`.
pub trait IoCtx<T> {
    fn ctx(self, path: impl Into<PathBuf>) -> Result<T>;
}
impl<T> IoCtx<T> for std::io::Result<T> {
    fn ctx(self, path: impl Into<PathBuf>) -> Result<T> {
        self.map_err(|e| Error::io(path, e))
    }
}
