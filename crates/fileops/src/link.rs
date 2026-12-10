use std::path::{Path, PathBuf};

use crate::copy::place_into;
use crate::error::{IoContext, Result};
use wnn_win32 as win32;

pub fn link_into(source: &Path, dest_dir: &Path) -> Result<PathBuf> {
    place_into(source, dest_dir, |source, link| {
        win32::symlink(link, source).at("link", source)
    })
}
