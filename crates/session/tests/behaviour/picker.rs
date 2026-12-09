use wnn_session::{Action, Exit};

use crate::support::{send, workspace};

#[test]
fn opening_a_file_in_picker_mode_picks_it() {
    let (root, mut session) = workspace(&["a.txt"], &[]);
    session.enable_picker();
    send(&mut session, &[Action::Open]);
    assert_eq!(
        session.exit(),
        Some(&Exit::Pick(vec![root.path().join("a.txt")]))
    );
}

#[test]
fn a_selection_is_picked_instead_of_the_hovered_file() {
    let (root, mut session) = workspace(&["a.txt", "b.txt"], &[]);
    session.enable_picker();
    send(&mut session, &[Action::SelectAll, Action::Open]);
    assert_eq!(
        session.exit(),
        Some(&Exit::Pick(vec![
            root.path().join("a.txt"),
            root.path().join("b.txt")
        ]))
    );
}

#[test]
fn directories_are_still_entered_in_picker_mode() {
    let (_root, mut session) = workspace(&[], &["d"]);
    session.enable_picker();
    send(&mut session, &[Action::Open]);
    assert!(session.exit().is_none());
}

#[test]
fn without_picker_mode_a_file_is_launched_not_picked() {
    let (_root, mut session) = workspace(&["a.txt"], &[]);
    send(&mut session, &[Action::Open]);
    assert!(session.exit().is_none());
}
