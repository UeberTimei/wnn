use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{IoContext, OpError, Result};
use crate::paths::{file_name, is_inside};
use crate::unique::unique_destination;

pub fn copy_into(source: &Path, dest_dir: &Path) -> Result<PathBuf> {
    let name = file_name(source)?;
    if is_inside(dest_dir, source) {
        return Err(OpError::IntoItself(source.to_path_buf()));
    }
    let target = unique_destination(dest_dir, name);
    copy_tree(source, &target)?;
    Ok(target)
}

pub(crate) fn copy_tree(source: &Path, target: &Path) -> Result<()> {
    let metadata = fs::symlink_metadata(source).at("read", source)?;
    if metadata.is_dir() {
        copy_dir(source, target)
    } else {
        fs::copy(source, target).map(|_| ()).at("copy", source)
    }
}

fn copy_dir(source: &Path, target: &Path) -> Result<()> {
    fs::create_dir(target).at("create", target)?;
    fs::read_dir(source)
        .at("read", source)?
        .try_for_each(|child| {
            let child = child.at("read", source)?.path();
            copy_tree(&child, &target.join(child.file_name().unwrap_or_default()))
        })
}
