use wnn_session::{Action, Mode};

use crate::support::{current_name, names, send, type_text, workspace};

#[test]
fn toggling_starts_an_always_on_filter() {
    let (_root, mut session) = workspace(&["alpha", "beta"], &[]);
    send(&mut session, &[Action::ToggleTypeToNav]);
    assert_eq!(session.mode(), Mode::Filter);
    type_text(&mut session, "bet");
    assert_eq!(names(&session), ["beta"]);
}

#[test]
fn toggling_again_returns_to_browsing() {
    let (_root, mut session) = workspace(&["alpha"], &[]);
    send(
        &mut session,
        &[Action::ToggleTypeToNav, Action::ToggleTypeToNav],
    );
    assert_eq!(session.mode(), Mode::Browse);
    assert!(!session.type_to_nav());
}

#[test]
fn the_filter_comes_back_after_cancelling() {
    let (_root, mut session) = workspace(&["alpha", "beta"], &[]);
    send(&mut session, &[Action::ToggleTypeToNav]);
    type_text(&mut session, "bet");
    send(&mut session, &[Action::Cancel]);
    assert_eq!(session.mode(), Mode::Filter);
    assert_eq!(names(&session).len(), 2);
}

#[test]
fn submit_opens_the_directory_under_the_cursor() {
    let (root, mut session) = workspace(&[], &["alpha/inner", "alps/inner"]);
    send(&mut session, &[Action::ToggleTypeToNav]);
    type_text(&mut session, "alp");
    send(&mut session, &[Action::Down, Action::Submit]);
    assert_eq!(session.context().cwd(), root.path().join("alps"));
    assert_eq!(session.mode(), Mode::Filter);
    assert_eq!(current_name(&session), "inner");
}

#[test]
fn backspace_on_an_empty_filter_goes_up() {
    let (root, mut session) = workspace(&[], &["alpha/inner", "alps"]);
    send(&mut session, &[Action::ToggleTypeToNav]);
    type_text(&mut session, "alph");
    assert_eq!(session.context().cwd(), root.path().join("alpha"));
    send(&mut session, &[Action::Backspace]);
    assert_eq!(session.context().cwd(), root.path());
}
