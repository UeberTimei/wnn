use std::path::{Path, PathBuf};

use crate::copy::copy_into;
use crate::error::Result;

pub fn duplicate(source: &Path) -> Result<PathBuf> {
    copy_into(source, wnn_text::parent(source).unwrap_or(source))
}
