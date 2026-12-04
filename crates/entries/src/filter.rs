use crate::entry::Entry;

pub fn filter_entries(entries: &[Entry], show_hidden: bool, needle: &str) -> Vec<Entry> {
    let needle = needle.to_lowercase();
    entries
        .iter()
        .filter(|entry| show_hidden || !entry.hidden)
        .filter(|entry| entry.name.to_lowercase().contains(&needle))
        .cloned()
        .collect()
}
