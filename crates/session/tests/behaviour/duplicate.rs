use wnn_session::Action;

use crate::support::{current_name, exists, send, workspace};

#[test]
fn duplicate_copies_the_current_entry_beside_it_and_focuses_the_copy() {
    let (root, mut session) = workspace(&["a.txt"], &[]);
    send(&mut session, &[Action::Duplicate]);
    assert!(exists(root.path(), "a.txt") && exists(root.path(), "a (1).txt"));
    assert_eq!(current_name(&session), "a (1).txt");
}

#[test]
fn duplicate_in_an_empty_directory_does_nothing() {
    let (_root, mut session) = workspace(&[], &[]);
    send(&mut session, &[Action::Duplicate]);
    assert!(session.context().entries().is_empty());
}
