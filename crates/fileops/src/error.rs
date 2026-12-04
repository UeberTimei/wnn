use std::io;
use std::path::{Path, PathBuf};

use wnn_text::describe_io;

#[derive(Debug)]
pub enum OpError {
    Io {
        action: &'static str,
        path: PathBuf,
        source: io::Error,
    },
    Exists(PathBuf),
    InvalidName(String),
    IntoItself(PathBuf),
}

impl OpError {
    pub fn message(&self) -> String {
        match self {
            Self::Io {
                action,
                path,
                source,
            } => [
                action,
                " ",
                &*path.to_string_lossy(),
                ": ",
                &*describe_io(source),
            ]
            .concat(),
            Self::Exists(path) => [&*path.to_string_lossy(), " already exists"].concat(),
            Self::InvalidName(name) => ["invalid name: \"", name, "\""].concat(),
            Self::IntoItself(path) => {
                ["cannot place ", &*path.to_string_lossy(), " inside itself"].concat()
            }
        }
    }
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
