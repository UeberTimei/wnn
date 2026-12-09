use wnn_session::Action;

use crate::support::{send, workspace};

#[test]
fn hover_reports_only_changes_of_the_hovered_path() {
    let (_root, mut session) = workspace(&["a", "b"], &[]);
    assert!(session.take_hover().is_some());
    assert!(session.take_hover().is_none());
    send(&mut session, &[Action::Down]);
    assert!(session.take_hover().is_some_and(|path| path.ends_with("b")));
}
