use std::path::Path;

use wnn_win32::{find_all, DIRECTORY, REPARSE_POINT};

use crate::entry::Entry;

pub fn dir_size(root: &Path) -> u64 {
    let mut total = 0;
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for found in find_all(&dir).unwrap_or_default() {
            if found.attributes & (DIRECTORY | REPARSE_POINT) == DIRECTORY {
                pending.push(dir.join(&found.name));
            } else {
                total += found.size;
            }
        }
    }
    total
}

pub fn fill_dir_sizes(entries: &mut [Entry]) {
    entries
        .iter_mut()
        .filter(|entry| entry.is_dir())
        .for_each(|entry| entry.size = dir_size(&entry.path));
}
