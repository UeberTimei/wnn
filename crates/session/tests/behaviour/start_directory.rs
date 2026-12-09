use wnn_session::Action;

use crate::support::{send, workspace};

#[test]
fn at_returns_to_the_directory_wnn_started_in() {
    let (_root, mut session) = workspace(&[], &["sub"]);
    let start = session.context().cwd().to_path_buf();
    send(&mut session, &[Action::Open]);
    assert_ne!(session.context().cwd(), start);
    send(&mut session, &[Action::GoStart]);
    assert_eq!(session.context().cwd(), start);
}

#[test]
fn at_works_from_another_context() {
    let (_root, mut session) = workspace(&[], &["sub"]);
    let start = session.context().cwd().to_path_buf();
    send(&mut session, &[Action::SwitchContext(1), Action::Open]);
    send(&mut session, &[Action::GoStart]);
    assert_eq!(session.context().cwd(), start);
}
