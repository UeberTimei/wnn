use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum OpError {
    #[error("{action} {path}: {source}")]
    Io {
        action: &'static str,
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("{0} already exists")]
    Exists(PathBuf),
    #[error("invalid name: {0:?}")]
    InvalidName(String),
    #[error("cannot place {0} inside itself")]
    IntoItself(PathBuf),
}

pub type Result<T> = std::result::Result<T, OpError>;

pub(crate) trait IoContext<T> {
    fn at(self, action: &'static str, path: &Path) -> Result<T>;
}

impl<T> IoContext<T> for io::Result<T> {
    fn at(self, action: &'static str, path: &Path) -> Result<T> {
        self.map_err(|source| OpError::Io {
            action,
            path: path.to_path_buf(),
            source,
        })
    }
}
