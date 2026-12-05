use wnn_session::Action;

use crate::support::{names, send, type_text, workspace};

#[test]
fn a_letter_can_be_replaced_in_the_middle() {
    let (_root, mut session) = workspace(&["krs", "mrs"], &[]);
    send(&mut session, &[Action::StartFilter]);
    type_text(&mut session, "mrs");
    send(
        &mut session,
        &[
            Action::CursorLeft,
            Action::CursorLeft,
            Action::CursorLeft,
            Action::CursorRight,
            Action::Backspace,
            Action::Char('k'),
        ],
    );
    assert_eq!(session.input().text(), "krs");
    assert_eq!(names(&session), ["krs"]);
}

#[test]
fn arrows_move_the_insertion_point() {
    let (_root, mut session) = workspace(&["abc"], &[]);
    send(&mut session, &[Action::StartFilter]);
    type_text(&mut session, "ac");
    send(&mut session, &[Action::CursorLeft, Action::Char('b')]);
    assert_eq!(session.input().text(), "abc");
    send(&mut session, &[Action::CursorRight, Action::Char('!')]);
    assert_eq!(session.input().text(), "abc!");
}

#[test]
fn arrows_stop_at_both_ends() {
    let (_root, mut session) = workspace(&["abc"], &[]);
    send(&mut session, &[Action::StartFilter]);
    type_text(&mut session, "bc");
    send(&mut session, &[Action::CursorRight, Action::CursorRight]);
    send(&mut session, &[Action::Char('d')]);
    send(&mut session, &[Action::CursorLeft; 5]);
    send(&mut session, &[Action::Char('a')]);
    assert_eq!(session.input().text(), "abcd");
}
