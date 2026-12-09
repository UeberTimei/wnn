use std::path::Path;

use wnn_text::{file_name, is_under, join, parent, root, split_extension};

#[test]
fn parent_walks_up_to_the_root_and_stops() {
    assert_eq!(parent(Path::new(r"C:\a\b")), Some(Path::new(r"C:\a")));
    assert_eq!(parent(Path::new(r"C:\a")), Some(Path::new(r"C:\")));
    assert_eq!(parent(Path::new(r"C:\a\")), Some(Path::new(r"C:\")));
    assert_eq!(parent(Path::new(r"C:\")), None);
    assert_eq!(parent(Path::new("a")), Some(Path::new("")));
    assert_eq!(
        parent(Path::new(r"\\host\share\dir")),
        Some(Path::new(r"\\host\share\"))
    );
    assert_eq!(parent(Path::new(r"\\host\share\")), None);
}

#[test]
fn file_name_is_the_last_component() {
    assert_eq!(file_name(Path::new(r"C:\a\b.txt")), Some("b.txt"));
    assert_eq!(file_name(Path::new(r"C:\a\")), Some("a"));
    assert_eq!(file_name(Path::new(r"C:\")), None);
    assert_eq!(file_name(Path::new(r"C:\a\..")), None);
}

#[test]
fn root_is_the_drive_or_share() {
    assert_eq!(root(Path::new(r"C:\a\b")), Some(Path::new(r"C:\")));
    assert_eq!(root(Path::new(r"\a")), Some(Path::new(r"\")));
    assert_eq!(
        root(Path::new(r"\\host\share\dir")),
        Some(Path::new(r"\\host\share\"))
    );
}

#[test]
fn extension_ignores_a_leading_dot() {
    assert_eq!(split_extension("a.tar.gz"), ("a.tar", Some("gz")));
    assert_eq!(split_extension(".bashrc"), (".bashrc", None));
    assert_eq!(split_extension("plain"), ("plain", None));
    assert_eq!(split_extension("dot."), ("dot", Some("")));
}

#[test]
fn join_adds_one_separator_only_when_needed() {
    assert_eq!(join(Path::new(r"C:\a"), "b"), Path::new(r"C:\a\b"));
    assert_eq!(join(Path::new(r"C:\"), "b"), Path::new(r"C:\b"));
    assert_eq!(join(Path::new(""), "b"), Path::new("b"));
}

#[test]
fn is_under_matches_whole_components() {
    assert!(is_under(r"c:\a\b", r"c:\a"));
    assert!(is_under(r"c:\a", r"c:\a\"));
    assert!(is_under(r"c:\a", "c:"));
    assert!(!is_under(r"c:\ab", r"c:\a"));
}
