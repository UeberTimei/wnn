use std::io;
use std::path::Path;

use crate::entry::Entry;

pub fn read_dir(path: &Path) -> io::Result<Vec<Entry>> {
    Ok(std::fs::read_dir(path)?
        .filter_map(Result::ok)
        .filter_map(|child| Entry::from_path(&child.path()).ok())
        .collect())
}
