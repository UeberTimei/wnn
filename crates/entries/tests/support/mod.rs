use std::path::PathBuf;

use wnn_entries::{Entry, Kind};

pub fn entry(name: &str, kind: Kind, size: u64) -> Entry {
    Entry {
        name: name.to_string(),
        path: PathBuf::from(name),
        kind,
        is_symlink: false,
        size,
        modified: None,
        hidden: name.starts_with('.'),
        readonly: false,
    }
}

pub fn names(entries: &[Entry]) -> Vec<&str> {
    entries.iter().map(|entry| entry.name.as_str()).collect()
}
