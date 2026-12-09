use std::path::{Path, PathBuf};

use wnn_text::lowercase;

use crate::error::{IoContext, OpError, Result};
use crate::paths::{file_name, validate_file_name};
use wnn_win32 as win32;

pub fn rename(path: &Path, new_name: &str) -> Result<PathBuf> {
    let new_name = validate_file_name(new_name)?;
    let current = file_name(path)?;
    let target = wnn_text::parent(path).map_or_else(
        || PathBuf::from(new_name),
        |parent| wnn_text::join(parent, new_name),
    );
    let only_case_differs = lowercase(current) == lowercase(new_name);
    if win32::exists(&target) && !only_case_differs {
        return Err(OpError::Exists(target));
    }
    win32::move_path(path, &target).at("rename", path)?;
    Ok(target)
}
