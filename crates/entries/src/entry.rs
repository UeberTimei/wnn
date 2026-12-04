use std::fs::{DirEntry, Metadata};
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
    pub fn from_dir_entry(child: &DirEntry) -> io::Result<Self> {
        let path = child.path();
        let link = child.metadata()?;
        let is_symlink = link.file_type().is_symlink();
        let followed = is_symlink.then(|| std::fs::metadata(&path).ok()).flatten();
        let target = followed.as_ref().unwrap_or(&link);
        let name = child.file_name().to_string_lossy().into_owned();
        Ok(Self {
            hidden: is_hidden(&name, &link),
            name,
            path,
            kind: kind_of(target),
            is_symlink,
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

fn kind_of(metadata: &Metadata) -> Kind {
    if metadata.is_dir() {
        Kind::Dir
    } else if metadata.is_file() {
        Kind::File
    } else {
        Kind::Other
    }
}
