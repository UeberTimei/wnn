use std::path::{Path, PathBuf};

use crate::copy::copy_tree;
use crate::error::{OpError, Result};
use crate::paths::{file_name, is_inside};
use crate::remove::remove;
use crate::unique::unique_destination;
use wnn_win32 as win32;

pub fn move_into(source: &Path, dest_dir: &Path) -> Result<PathBuf> {
    let name = file_name(source)?;
    if wnn_text::parent(source).is_some_and(|parent| parent.as_os_str() == dest_dir.as_os_str()) {
        return Ok(source.to_path_buf());
    }
    if is_inside(dest_dir, source) {
        return Err(OpError::IntoItself(source.to_path_buf()));
    }
    let target = unique_destination(dest_dir, name);
    win32::move_path(source, &target).or_else(|_| copy_then_remove(source, &target))?;
    Ok(target)
}

fn copy_then_remove(source: &Path, target: &Path) -> Result<()> {
    copy_tree(source, target)?;
    remove(source)
}
