use wnn_session::{Action, Mode};

use crate::support::{names, send, type_text, workspace};

#[test]
fn a_unique_directory_match_is_entered() {
    let (root, mut session) = workspace(&["notes.txt"], &["projects/inner"]);
    send(&mut session, &[Action::StartFilter]);
    type_text(&mut session, "proj");
    assert_eq!(session.context().cwd(), root.path().join("projects"));
    assert_eq!(session.mode(), Mode::Browse);
    assert_eq!(names(&session), ["inner"]);
    assert!(session.context().filter().is_empty());
}

#[test]
fn a_unique_file_match_stays_in_the_filter() {
    let (root, mut session) = workspace(&["notes.txt"], &["projects"]);
    send(&mut session, &[Action::StartFilter]);
    type_text(&mut session, "note");
    assert_eq!(session.context().cwd(), root.path());
    assert_eq!(session.mode(), Mode::Filter);
}

#[test]
fn several_matches_are_not_entered() {
    let (root, mut session) = workspace(&[], &["alpha", "alps"]);
    send(&mut session, &[Action::StartFilter]);
    type_text(&mut session, "alp");
    assert_eq!(session.context().cwd(), root.path());
    assert_eq!(names(&session), ["alpha", "alps"]);
}
