use std::path::{Path, PathBuf};

use crate::copy::copy_tree;
use crate::error::Result;
use crate::paths::file_name;
use crate::unique::unique_destination;

pub fn duplicate(source: &Path) -> Result<PathBuf> {
    let target = unique_destination(source.parent().unwrap_or(source), file_name(source)?);
    copy_tree(source, &target)?;
    Ok(target)
}
