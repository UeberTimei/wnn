mod support;

use support::{entry, names};
use wnn_entries::{filter_entries, FilterMode, Kind};

fn sample() -> Vec<wnn_entries::Entry> {
    vec![
        entry("Notes.md", Kind::File, 1),
        entry(".secret", Kind::File, 1),
        entry("main.rs", Kind::File, 1),
    ]
}

#[test]
fn hidden_entries_are_dropped_unless_requested() {
    let visible = filter_entries(&sample(), false, FilterMode::Substring, "");
    assert_eq!(names(&visible), ["Notes.md", "main.rs"]);
    assert_eq!(
        filter_entries(&sample(), true, FilterMode::Substring, "").len(),
        3
    );
}

#[test]
fn needle_matches_case_insensitive_substrings() {
    let matched = filter_entries(&sample(), true, FilterMode::Substring, "NOTE");
    assert_eq!(names(&matched), ["Notes.md"]);
}

#[test]
fn unmatched_needle_yields_nothing() {
    assert!(filter_entries(&sample(), true, FilterMode::Substring, "zzz").is_empty());
}
