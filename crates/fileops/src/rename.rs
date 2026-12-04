use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{IoContext, OpError, Result};
use crate::paths::{file_name, validate_file_name};

pub fn rename(path: &Path, new_name: &str) -> Result<PathBuf> {
    let new_name = validate_file_name(new_name)?;
    let current = file_name(path)?.to_string_lossy();
    let target = path.with_file_name(new_name);
    let only_case_differs = current.to_lowercase() == new_name.to_lowercase();
    if target.exists() && !only_case_differs {
        return Err(OpError::Exists(target));
    }
    fs::rename(path, &target).at("rename", path)?;
    Ok(target)
}
