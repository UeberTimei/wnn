use wnn_session::Action;

use crate::support::{current_name, send, workspace};

#[test]
fn opening_a_file_keeps_the_cursor_by_default() {
    let (_root, mut session) = workspace(&["a.txt", "b.txt"], &[]);
    send(&mut session, &[Action::Open]);
    assert_eq!(current_name(&session), "a.txt");
}

#[test]
fn opening_a_file_advances_once_auto_next_is_on() {
    let (_root, mut session) = workspace(&["a.txt", "b.txt"], &[]);
    send(&mut session, &[Action::ToggleAutoNext, Action::Open]);
    assert_eq!(current_name(&session), "b.txt");
}

#[test]
fn auto_next_stays_on_the_last_entry() {
    let (_root, mut session) = workspace(&["a.txt"], &[]);
    send(&mut session, &[Action::ToggleAutoNext, Action::Open]);
    assert_eq!(current_name(&session), "a.txt");
}
