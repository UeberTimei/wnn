mod support;

use support::{entry, names};
use wnn_entries::{sort_entries, Kind, Sort};

fn sorted(files: &[&str]) -> Vec<String> {
    let mut entries: Vec<_> = files
        .iter()
        .map(|name| entry(name, Kind::File, 0))
        .collect();
    sort_entries(&mut entries, Sort::default());
    names(&entries).into_iter().map(String::from).collect()
}

#[test]
fn numeric_names_follow_numeric_order() {
    assert_eq!(sorted(&["10", "2", "1"]), ["1", "2", "10"]);
}

#[test]
fn numeric_names_come_before_other_names() {
    assert_eq!(sorted(&["alpha", "5", "Beta"]), ["5", "alpha", "Beta"]);
}

#[test]
fn equal_numbers_fall_back_to_alphabetical_order() {
    assert_eq!(sorted(&["1b", "1a"]), ["1a", "1b"]);
}
