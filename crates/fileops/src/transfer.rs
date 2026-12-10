use std::path::{Path, PathBuf};

use crate::copy::{copy_tree, place_into};
use crate::error::Result;
use crate::remove::remove;
use wnn_win32 as win32;

pub fn move_into(source: &Path, dest_dir: &Path) -> Result<PathBuf> {
    if wnn_text::parent(source).is_some_and(|parent| parent.as_os_str() == dest_dir.as_os_str()) {
        return Ok(source.to_path_buf());
    }
    place_into(source, dest_dir, |source, target| {
        win32::move_path(source, target).or_else(|_| copy_then_remove(source, target))?;
        Ok(())
    })
}

fn copy_then_remove(source: &Path, target: &Path) -> Result<()> {
    copy_tree(source, target)?;
    remove(source)
}
