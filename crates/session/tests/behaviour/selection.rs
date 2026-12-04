use wnn_session::Action;

use crate::support::{send, workspace};

#[test]
fn toggle_select_marks_the_entry_and_advances() {
    let (root, mut session) = workspace(&["a", "b"], &[]);
    send(&mut session, &[Action::ToggleSelect]);
    assert!(session.selection().contains(&root.path().join("a")));
    assert_eq!(session.context().cursor(), 1);
}

#[test]
fn select_all_then_invert_leaves_nothing_selected() {
    let (_root, mut session) = workspace(&["a", "b", "c"], &[]);
    send(&mut session, &[Action::SelectAll]);
    assert_eq!(session.selection().len(), 3);
    send(&mut session, &[Action::InvertSelection]);
    assert!(session.selection().is_empty());
}

#[test]
fn escape_clears_the_selection() {
    let (_root, mut session) = workspace(&["a"], &[]);
    send(&mut session, &[Action::SelectAll, Action::Escape]);
    assert!(session.selection().is_empty());
}

#[test]
fn selection_survives_changing_directory() {
    let (root, mut session) = workspace(&["a"], &["sub"]);
    send(&mut session, &[Action::Last, Action::ToggleSelect]);
    send(&mut session, &[Action::First, Action::Open]);
    assert!(session.selection().contains(&root.path().join("a")));
}
