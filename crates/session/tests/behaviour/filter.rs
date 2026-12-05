use wnn_session::{Action, Mode};

use crate::support::{names, send, type_text, workspace};

#[test]
fn typing_narrows_the_listing_live() {
    let (_root, mut session) = workspace(&["alpha", "beta", "alps"], &[]);
    send(&mut session, &[Action::StartFilter]);
    type_text(&mut session, "alp");
    assert_eq!(names(&session), ["alpha", "alps"]);
    send(&mut session, &[Action::Backspace]);
    assert_eq!(names(&session), ["alpha", "alps"]);
    send(&mut session, &[Action::Backspace, Action::Backspace]);
    assert_eq!(names(&session).len(), 3);
}

#[test]
fn submit_keeps_the_filter_and_returns_to_browsing() {
    let (_root, mut session) = workspace(&["alpha", "beta"], &[]);
    send(&mut session, &[Action::StartFilter]);
    type_text(&mut session, "bet");
    send(&mut session, &[Action::Submit]);
    assert_eq!(session.mode(), Mode::Browse);
    assert_eq!(names(&session), ["beta"]);
}

#[test]
fn slash_inside_the_filter_switches_to_fuzzy_matching() {
    let (_root, mut session) = workspace(&["alpha", "beta", "apple"], &[]);
    send(&mut session, &[Action::StartFilter]);
    type_text(&mut session, "ale");
    assert!(names(&session).is_empty());
    send(&mut session, &[Action::Char('/')]);
    assert_eq!(names(&session), ["apple"]);
}

#[test]
fn cancel_discards_the_filter() {
    let (_root, mut session) = workspace(&["alpha", "beta"], &[]);
    send(&mut session, &[Action::StartFilter]);
    type_text(&mut session, "bet");
    send(&mut session, &[Action::Cancel]);
    assert_eq!(names(&session).len(), 2);
}

#[test]
fn escape_in_browse_mode_clears_a_kept_filter() {
    let (_root, mut session) = workspace(&["alpha", "beta"], &[]);
    send(&mut session, &[Action::StartFilter]);
    type_text(&mut session, "bet");
    send(&mut session, &[Action::Submit, Action::Escape]);
    assert_eq!(names(&session).len(), 2);
}
