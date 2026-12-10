use std::path::{Path, PathBuf};

use crate::error::Result;
use crate::named::move_as;

pub fn rename(path: &Path, new_name: &str) -> Result<PathBuf> {
    move_as(path, path.parent().unwrap_or(path), new_name)
}
