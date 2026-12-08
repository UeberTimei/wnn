use std::path::{Path, PathBuf};

use wnn_win32::{Found, DIRECTORY, READONLY, REPARSE_POINT};

use crate::hidden::is_hidden;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Dir,
    File,
}

#[derive(Debug, Clone)]
pub struct Entry {
    pub name: String,
    pub path: PathBuf,
    pub kind: Kind,
    pub is_symlink: bool,
    pub size: u64,
    /// Windows FILETIME ticks (100 ns since 1601); zero when unknown.
    pub modified: u64,
    pub accessed: u64,
    pub created: u64,
    pub hidden: bool,
    pub readonly: bool,
    /// True while a background scan has yet to size this directory.
    pub measuring: bool,
}

impl Entry {
    pub(crate) fn from_found(dir: &Path, found: Found) -> Self {
        let kind = if found.attributes & DIRECTORY != 0 {
            Kind::Dir
        } else {
            Kind::File
        };
        Self {
            hidden: is_hidden(&found.name, found.attributes),
            path: dir.join(&found.name),
            name: found.name,
            kind,
            is_symlink: found.attributes & REPARSE_POINT != 0,
            size: found.size,
            modified: found.written,
            accessed: found.accessed,
            created: found.created,
            readonly: found.attributes & READONLY != 0,
            measuring: false,
        }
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
