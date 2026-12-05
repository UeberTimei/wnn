mod support;

use support::{entry, names};
use wnn_entries::{sort_entries, Kind, Sort, SortMode};

fn stamped(name: &str, accessed: u64, created: u64) -> wnn_entries::Entry {
    let mut stamped = entry(name, Kind::File, 0);
    stamped.accessed = accessed;
    stamped.created = created;
    stamped
}

fn sorted_by(mode: SortMode) -> Vec<String> {
    let mut entries = vec![
        stamped("old-read-new-made", 1, 3),
        stamped("new-read-old-made", 3, 1),
        stamped("middle", 2, 2),
    ];
    let sort = Sort {
        mode,
        reverse: false,
    };
    sort_entries(&mut entries, sort);
    names(&entries).into_iter().map(String::from).collect()
}

#[test]
fn access_time_puts_the_most_recently_read_first() {
    assert_eq!(
        sorted_by(SortMode::Accessed),
        ["new-read-old-made", "middle", "old-read-new-made"]
    );
}

#[test]
fn change_time_puts_the_newest_first() {
    assert_eq!(
        sorted_by(SortMode::Created),
        ["old-read-new-made", "middle", "new-read-old-made"]
    );
}
