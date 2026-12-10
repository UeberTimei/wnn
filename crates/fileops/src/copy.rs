use std::path::{Path, PathBuf};

use wnn_entries::read_dir;

use crate::error::{IoContext, OpError, Result};
use crate::paths::{file_name, is_inside};
use crate::unique::unique_destination;
use wnn_win32::{self as win32, DIRECTORY};

pub fn copy_into(source: &Path, dest_dir: &Path) -> Result<PathBuf> {
    place_into(source, dest_dir, copy_tree)
}

pub(crate) fn place_into(
    source: &Path,
    dest_dir: &Path,
    place: fn(&Path, &Path) -> Result<()>,
) -> Result<PathBuf> {
    let name = file_name(source)?;
    if is_inside(dest_dir, source) {
        return Err(OpError::IntoItself(source.to_path_buf()));
    }
    let target = unique_destination(dest_dir, name);
    place(source, &target)?;
    Ok(target)
}

pub(crate) fn copy_tree(source: &Path, target: &Path) -> Result<()> {
    let attributes = win32::attributes(source).at("read", source)?;
    if attributes & DIRECTORY != 0 {
        copy_dir(source, target)
    } else {
        win32::copy_file(source, target).at("copy", source)
    }
}

fn copy_dir(source: &Path, target: &Path) -> Result<()> {
    win32::create_dir(target).at("create", target)?;
    read_dir(source)
        .at("read", source)?
        .iter()
        .try_for_each(|child| copy_tree(&child.path, &wnn_text::join(target, &child.name)))
}
