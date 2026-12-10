use std::path::{Path, PathBuf};

use wnn_text::lowercase;

use crate::copy::copy_tree;
use crate::error::{IoContext, OpError, Result};
use crate::paths::{file_name, validate_file_name};
use wnn_win32 as win32;

pub fn copy_as(source: &Path, dest_dir: &Path, name: &str) -> Result<PathBuf> {
    let target = free_target(source, dest_dir, name)?;
    copy_tree(source, &target)?;
    Ok(target)
}

pub fn move_as(source: &Path, dest_dir: &Path, name: &str) -> Result<PathBuf> {
    let target = free_target(source, dest_dir, name)?;
    win32::move_path(source, &target).at("rename", source)?;
    Ok(target)
}

fn free_target(source: &Path, dest_dir: &Path, name: &str) -> Result<PathBuf> {
    let name = validate_file_name(name)?;
    let target = dest_dir.join(name);
    let only_case_differs = lowercase(&file_name(source)?.to_string_lossy()) == lowercase(name);
    if win32::exists(&target) && !only_case_differs {
        return Err(OpError::Exists(target));
    }
    Ok(target)
}
