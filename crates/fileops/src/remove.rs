use std::fs::{self, Metadata};
use std::path::Path;

use crate::error::{IoContext, Result};

pub fn remove(path: &Path) -> Result<()> {
    let metadata = fs::symlink_metadata(path).at("read", path)?;
    let outcome = if metadata.is_dir() {
        fs::remove_dir_all(path)
    } else if metadata.is_symlink() && path.is_dir() {
        fs::remove_dir(path)
    } else {
        clear_readonly(path, &metadata);
        fs::remove_file(path)
    };
    outcome.at("delete", path)
}

// The readonly attribute blocks deletion on Windows but not on Unix.
#[cfg(windows)]
#[allow(clippy::permissions_set_readonly_false)]
fn clear_readonly(path: &Path, metadata: &Metadata) {
    let mut permissions = metadata.permissions();
    if permissions.readonly() {
        permissions.set_readonly(false);
        let _ = fs::set_permissions(path, permissions);
    }
}

#[cfg(not(windows))]
fn clear_readonly(_path: &Path, _metadata: &Metadata) {}
