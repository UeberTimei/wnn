use std::path::PathBuf;

use wnn_entries::{Entry, Kind};

pub fn entry(name: &str, kind: Kind, size: u64) -> Entry {
    Entry {
        name: name.to_string(),
        path: PathBuf::from(name),
        kind,
        is_symlink: false,
        size,
        modified: 0,
        accessed: 0,
        created: 0,
        hidden: name.starts_with('.'),
        readonly: false,
        measuring: false,
    }
}

pub fn names(entries: &[Entry]) -> Vec<&str> {
    entries.iter().map(|entry| entry.name.as_str()).collect()
}
