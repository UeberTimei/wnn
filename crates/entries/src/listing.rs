use std::io;
use std::path::Path;

use wnn_win32::find_all;

use crate::entry::Entry;

pub fn read_dir(path: &Path) -> io::Result<Vec<Entry>> {
    Ok(find_all(path)?
        .into_iter()
        .map(|found| Entry::from_found(path, found))
        .collect())
}
