use std::io;
use std::path::Path;

use wnn_win32::{find_all, find_one, full_path};

use crate::entry::Entry;

pub fn read_dir(path: &Path) -> io::Result<Vec<Entry>> {
    Ok(find_all(path)?
        .into_iter()
        .map(|found| Entry::from_found(path, found))
        .collect())
}

pub fn read_paths(lines: &str) -> Vec<Entry> {
    let mut entries = Vec::new();
    for line in lines.lines() {
        if let Ok(path) = full_path(Path::new(line)) {
            if let (Ok(found), Some(parent)) = (find_one(&path), wnn_text::parent(&path)) {
                entries.push(Entry::from_found(parent, found));
            }
        }
    }
    entries
}
