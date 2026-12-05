use std::path::Path;

use wnn_entries::{OrderTable, Sort, SortMode};

#[test]
fn finds_the_order_for_a_directory_case_insensitively() {
    let table = OrderTable::parse("t:C:\\Users\\Me\\Downloads;S:D:\\tmp");
    let found = table.lookup(Path::new("c:\\users\\me\\downloads"));
    assert_eq!(
        found,
        Some(Sort {
            mode: SortMode::Modified,
            reverse: false
        })
    );
}

#[test]
fn uppercase_keys_reverse_the_order() {
    let table = OrderTable::parse("t:C:\\Users\\Me\\Downloads;S:D:\\tmp");
    let found = table.lookup(Path::new("D:\\tmp\\"));
    assert_eq!(
        found,
        Some(Sort {
            mode: SortMode::Size,
            reverse: true
        })
    );
}

#[test]
fn unknown_directories_and_keys_have_no_order() {
    let table = OrderTable::parse("z:C:\\a;s:C:\\b");
    assert_eq!(table.lookup(Path::new("C:\\a")), None);
    assert_eq!(table.lookup(Path::new("C:\\other")), None);
}
