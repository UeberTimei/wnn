mod support;

use support::{entry, names};
use wnn_entries::{sort_entries, Kind, Sort, SortMode};

fn sample() -> Vec<wnn_entries::Entry> {
    vec![
        entry("b.txt", Kind::File, 10),
        entry("Zeta", Kind::Dir, 0),
        entry("a.rs", Kind::File, 300),
        entry("alpha", Kind::Dir, 0),
    ]
}

#[test]
fn directories_come_first_then_names_case_insensitively() {
    let mut entries = sample();
    sort_entries(&mut entries, Sort::default());
    assert_eq!(names(&entries), ["alpha", "Zeta", "a.rs", "b.txt"]);
}

#[test]
fn size_mode_puts_largest_files_first() {
    let mut entries = sample();
    let sort = Sort {
        mode: SortMode::Size,
        reverse: false,
    };
    sort_entries(&mut entries, sort);
    assert_eq!(names(&entries), ["alpha", "Zeta", "a.rs", "b.txt"]);
}

#[test]
fn reverse_flips_order_inside_each_group() {
    let mut entries = sample();
    let sort = Sort {
        mode: SortMode::Name,
        reverse: true,
    };
    sort_entries(&mut entries, sort);
    assert_eq!(names(&entries), ["Zeta", "alpha", "b.txt", "a.rs"]);
}

#[test]
fn extension_mode_groups_files_by_extension() {
    let mut entries = sample();
    let sort = Sort {
        mode: SortMode::Extension,
        reverse: false,
    };
    sort_entries(&mut entries, sort);
    assert_eq!(names(&entries), ["alpha", "Zeta", "a.rs", "b.txt"]);
}

#[test]
fn sort_modes_cycle_back_to_name() {
    let mut mode = SortMode::Name;
    for _ in 0..6 {
        mode = mode.next();
    }
    assert_eq!(mode, SortMode::Name);
}
