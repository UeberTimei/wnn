use std::fs;

use wnn_session::{Action, OrderTable, Session};

use crate::support::{names, send};

fn session_with_order(key: char) -> (tempfile::TempDir, Session) {
    let root = tempfile::tempdir().unwrap();
    let sub = root.path().join("sub");
    fs::create_dir(&sub).unwrap();
    fs::write(sub.join("a-small"), "x").unwrap();
    fs::write(sub.join("b-big"), "x".repeat(100)).unwrap();
    let table = OrderTable::parse(&format!("{key}:{}", sub.display()));
    let session = Session::with_orders(root.path().to_path_buf(), table).unwrap();
    (root, session)
}

#[test]
fn a_listed_directory_uses_its_own_order() {
    let (_root, mut session) = session_with_order('s');
    send(&mut session, &[Action::Open]);
    assert_eq!(names(&session), ["b-big", "a-small"]);
}

#[test]
fn leaving_the_directory_restores_the_default_order() {
    let (_root, mut session) = session_with_order('s');
    send(&mut session, &[Action::Open, Action::Parent, Action::Open]);
    send(&mut session, &[Action::Parent]);
    assert_eq!(session.context().sort().mode.label(), "name");
}

#[test]
fn choosing_an_order_by_hand_overrides_the_table() {
    let (_root, mut session) = session_with_order('s');
    send(&mut session, &[Action::CycleSort, Action::Open]);
    assert_eq!(session.context().sort().mode.label(), "size");
    send(&mut session, &[Action::CycleSort]);
    assert_eq!(session.context().sort().mode.label(), "mtime");
}
