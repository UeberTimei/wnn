mod support;

use support::{entry, names};
use wnn_entries::{filter_entries, Entry, FilterMode, Kind};

fn files(list: &[&str]) -> Vec<Entry> {
    list.iter().map(|name| entry(name, Kind::File, 1)).collect()
}

#[test]
fn characters_match_in_order_with_gaps() {
    let all = files(&["main.rs", "readme.md", "mars"]);
    let matched = filter_entries(&all, true, FilterMode::Fuzzy, "mrs");
    assert_eq!(names(&matched), ["main.rs", "mars"]);
}

#[test]
fn separators_are_interchangeable() {
    let all = files(&["my_file.txt", "other.txt"]);
    let matched = filter_entries(&all, true, FilterMode::Fuzzy, "my-f");
    assert_eq!(names(&matched), ["my_file.txt"]);
}
