use wnn_session::{Action, Mode};

use crate::support::{exists, send, send_with_clipboard, workspace};

#[test]
fn delete_needs_confirmation() {
    let (root, mut session) = workspace(&["a"], &[]);
    send(&mut session, &[Action::StartDelete]);
    assert_eq!(session.mode(), Mode::ConfirmDelete);
    send(&mut session, &[Action::Char('n')]);
    assert!(exists(root.path(), "a"));
    send(&mut session, &[Action::StartDelete, Action::Char('y')]);
    assert!(!exists(root.path(), "a"));
}

#[test]
fn delete_removes_the_whole_selection() {
    let (root, mut session) = workspace(&["a", "b", "c"], &[]);
    send(&mut session, &[Action::ToggleSelect, Action::ToggleSelect]);
    send(&mut session, &[Action::StartDelete, Action::Char('y')]);
    assert!(!exists(root.path(), "a") && !exists(root.path(), "b"));
    assert!(exists(root.path(), "c"));
    assert!(session.selection().is_empty());
}

#[test]
fn paste_copy_duplicates_the_selection_into_the_current_directory() {
    let (root, mut session) = workspace(&["a", "dest/keep"], &["dest"]);
    send(&mut session, &[Action::Last, Action::ToggleSelect]);
    send(
        &mut session,
        &[Action::First, Action::Open, Action::PasteCopy],
    );
    assert!(exists(root.path(), "dest/a") && exists(root.path(), "a"));
    assert!(session.selection().is_empty());
}

#[test]
fn paste_move_relocates_the_selection() {
    let (root, mut session) = workspace(&["a"], &["dest"]);
    send(&mut session, &[Action::Last, Action::ToggleSelect]);
    send(
        &mut session,
        &[Action::First, Action::Open, Action::PasteMove],
    );
    assert!(exists(root.path(), "dest/a") && !exists(root.path(), "a"));
}

#[test]
fn paste_without_a_selection_explains_itself() {
    let (_root, mut session) = workspace(&["a"], &[]);
    send_with_clipboard(&mut session, &[], &[Action::PasteCopy]);
    assert_eq!(session.status(), Some("nothing selected"));
}

#[test]
fn paste_without_a_selection_uses_the_clipboard_paths() {
    let (root, mut session) = workspace(&["a"], &["dest"]);
    send_with_clipboard(
        &mut session,
        &[root.path().join("a")],
        &[Action::First, Action::Open, Action::PasteCopy],
    );
    assert!(exists(root.path(), "dest/a") && exists(root.path(), "a"));
}
