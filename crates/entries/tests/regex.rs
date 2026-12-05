mod support;

use support::{entry, names};
use wnn_entries::{filter_entries, Entry, FilterMode, Kind};

fn files(list: &[&str]) -> Vec<Entry> {
    list.iter().map(|name| entry(name, Kind::File, 1)).collect()
}

fn matching(pattern: &str) -> Vec<String> {
    let all = files(&["main.rs", "Cargo.toml", "notes.txt", "a1.log", "ab.log"]);
    let matched = filter_entries(&all, true, FilterMode::Regex, pattern);
    names(&matched).into_iter().map(String::from).collect()
}

#[test]
fn anchors_pin_both_ends() {
    assert_eq!(matching("^main"), ["main.rs"]);
    assert_eq!(matching("txt$"), ["notes.txt"]);
}

#[test]
fn dot_and_star_span_characters() {
    assert_eq!(matching("m.*rs"), ["main.rs"]);
}

#[test]
fn plus_and_question_count_repeats() {
    assert_eq!(matching("a1?.log"), ["a1.log"]);
    assert_eq!(matching("^a.+g$"), ["a1.log", "ab.log"]);
}

#[test]
fn matching_ignores_case() {
    assert_eq!(matching("CARGO"), ["Cargo.toml"]);
}
