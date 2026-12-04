use std::fs;
use std::path::Path;

use crate::entry::Entry;

pub fn dir_size(root: &Path) -> u64 {
    let mut total = 0;
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let Ok(children) = fs::read_dir(&dir) else {
            continue;
        };
        for child in children.flatten() {
            match child.metadata() {
                Ok(metadata) if metadata.is_dir() => pending.push(child.path()),
                Ok(metadata) => total += metadata.len(),
                Err(_) => {}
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
