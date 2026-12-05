use wnn_text::lowercase;

use crate::entry::Entry;
use crate::filter_mode::FilterMode;
use crate::fuzzy::fuzzy_matches;

pub fn filter_entries(
    entries: &[Entry],
    show_hidden: bool,
    mode: FilterMode,
    needle: &str,
) -> Vec<Entry> {
    let lowered = lowercase(needle);
    let mut kept = entries.to_vec();
    kept.retain(|entry| {
        (show_hidden || !entry.hidden)
            && match mode {
                FilterMode::Substring => lowercase(&entry.name).contains(&lowered),
                FilterMode::Fuzzy => fuzzy_matches(&lowered, &entry.name),
            }
    });
    kept
}
