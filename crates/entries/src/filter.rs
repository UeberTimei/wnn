use wnn_text::lowercase;

use crate::entry::Entry;
use crate::filter_mode::FilterMode;
use crate::fuzzy::fuzzy_matches;
use crate::regex::regex_matches;

fn matches(mode: FilterMode, needle: &str, name: &str) -> bool {
    match mode {
        FilterMode::Substring => {
            needle.is_empty()
                || name
                    .as_bytes()
                    .windows(needle.len())
                    .any(|window| window == needle.as_bytes())
        }
        FilterMode::Fuzzy => fuzzy_matches(needle, name),
        FilterMode::Regex => regex_matches(needle, name),
    }
}

pub fn filter_entries(
    entries: &[Entry],
    show_hidden: bool,
    mode: FilterMode,
    needle: &str,
) -> Vec<Entry> {
    let lowered = lowercase(needle);
    let mut kept = entries.to_vec();
    kept.retain(|entry| {
        (show_hidden || !entry.hidden) && matches(mode, &lowered, &lowercase(&entry.name))
    });
    kept
}
