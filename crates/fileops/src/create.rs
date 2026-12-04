use std::path::{Path, PathBuf};

use crate::error::{IoContext, OpError, Result};
use crate::paths::validate_relative;
use wnn_win32 as win32;

const SEPARATORS: [char; 2] = ['/', '\\'];

/// Creates a file, or a directory when `name` ends with a separator.
/// Returns the new entry's top-level path inside `dir`.
pub fn create(dir: &Path, name: &str) -> Result<PathBuf> {
    let wants_dir = name.trim_end().ends_with(SEPARATORS);
    let relative = validate_relative(name.trim_end().trim_end_matches(SEPARATORS))?;
    let target = dir.join(relative);
    if win32::exists(&target) {
        return Err(OpError::Exists(target));
    }
    if wants_dir {
        win32::create_dir_all(&target).at("create", &target)?;
    } else {
        create_file(&target)?;
    }
    Ok(top_level(dir, relative))
}

fn create_file(target: &Path) -> Result<()> {
    if let Some(parent) = target.parent() {
        win32::create_dir_all(parent).at("create", parent)?;
    }
    win32::create_new_file(target).at("create", target)
}

fn top_level(dir: &Path, relative: &Path) -> PathBuf {
    relative
        .components()
        .next()
        .map_or_else(|| dir.to_path_buf(), |first| dir.join(first))
}
