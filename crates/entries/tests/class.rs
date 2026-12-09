use std::path::PathBuf;

use wnn_entries::{Class, Entry, Kind};

fn entry(name: &str, kind: Kind, is_symlink: bool, hidden: bool) -> Entry {
    Entry {
        name: name.to_string(),
        path: PathBuf::from(name),
        kind,
        is_symlink,
        size: 0,
        modified: 0,
        accessed: 0,
        created: 0,
        hidden,
        readonly: false,
        measuring: false,
    }
}

#[test]
fn classifies_by_kind_and_extension() {
    let class_of = |name, kind, link, hidden| entry(name, kind, link, hidden).class();
    assert_eq!(class_of("d", Kind::Dir, false, false), Class::Directory);
    assert_eq!(class_of("d", Kind::Dir, true, false), Class::Symlink);
    assert_eq!(
        class_of("Tool.EXE", Kind::File, false, false),
        Class::Executable
    );
    assert_eq!(class_of(".rc", Kind::File, false, true), Class::Hidden);
    assert_eq!(class_of("a.txt", Kind::File, false, false), Class::Regular);
}
