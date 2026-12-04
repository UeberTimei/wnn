use wnn_text::lowercase;

use crate::entry::Entry;

pub fn filter_entries(entries: &[Entry], show_hidden: bool, needle: &str) -> Vec<Entry> {
    let needle = lowercase(needle);
    entries
        .iter()
        .filter(|entry| show_hidden || !entry.hidden)
        .filter(|entry| lowercase(&entry.name).contains(&needle))
        .cloned()
        .collect()
}
