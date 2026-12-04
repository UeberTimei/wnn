use std::fs::Metadata;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::hidden::is_hidden;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Dir,
    File,
    Other,
}

#[derive(Debug, Clone)]
pub struct Entry {
    pub name: String,
    pub path: PathBuf,
    pub kind: Kind,
    pub is_symlink: bool,
    pub size: u64,
    pub modified: Option<SystemTime>,
    pub hidden: bool,
    pub readonly: bool,
}

impl Entry {
    pub fn from_path(path: &Path) -> io::Result<Self> {
        let link = std::fs::symlink_metadata(path)?;
        let target = std::fs::metadata(path).unwrap_or_else(|_| link.clone());
        let name = display_name(path);
        Ok(Self {
            hidden: is_hidden(&name, &link),
            name,
            path: path.to_path_buf(),
            kind: kind_of(&target),
            is_symlink: link.file_type().is_symlink(),
            size: target.len(),
            modified: target.modified().ok(),
            readonly: target.permissions().readonly(),
        })
    }

    pub fn is_dir(&self) -> bool {
        self.kind == Kind::Dir
    }

    pub fn extension(&self) -> Option<&str> {
        Path::new(&self.name)
            .extension()
            .and_then(|extension| extension.to_str())
    }
}

fn display_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

fn kind_of(metadata: &Metadata) -> Kind {
    if metadata.is_dir() {
        Kind::Dir
    } else if metadata.is_file() {
        Kind::File
    } else {
        Kind::Other
    }
}
