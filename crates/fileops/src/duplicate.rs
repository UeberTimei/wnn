use std::path::{Path, PathBuf};

use crate::copy::copy_into;
use crate::error::Result;

pub fn duplicate(source: &Path) -> Result<PathBuf> {
    copy_into(source, source.parent().unwrap_or(source))
}
