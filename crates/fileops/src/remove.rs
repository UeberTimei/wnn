use std::io;
use std::path::Path;

use wnn_entries::read_dir;

use crate::error::{IoContext, Result};
use wnn_win32::{self as win32, DIRECTORY, READONLY, REPARSE_POINT};

pub fn remove(path: &Path) -> Result<()> {
    let attributes = win32::attributes(path).at("read", path)?;
    remove_with(path, attributes).at("delete", path)
}

pub fn trash(path: &Path) -> Result<()> {
    win32::trash(path).at("trash", path)
}

fn remove_with(path: &Path, attributes: u32) -> io::Result<()> {
    if attributes & READONLY != 0 {
        let _ = win32::set_attributes(path, attributes & !READONLY);
    }
    match attributes & (DIRECTORY | REPARSE_POINT) {
        0 | REPARSE_POINT => win32::remove_file(path),
        DIRECTORY => {
            read_dir(path)?
                .iter()
                .try_for_each(|child| remove_with(&child.path, child_attributes(child)))?;
            win32::remove_dir(path)
        }
        _ => win32::remove_dir(path),
    }
}

fn child_attributes(child: &wnn_entries::Entry) -> u32 {
    let directory = if child.is_dir() { DIRECTORY } else { 0 };
    let link = if child.is_symlink { REPARSE_POINT } else { 0 };
    let readonly = if child.readonly { READONLY } else { 0 };
    directory | link | readonly
}
