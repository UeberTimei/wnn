use wnn_session::{Action, Mode};

use crate::support::{current_name, send, workspace};

#[test]
fn preview_follows_the_cursor_and_closes_on_escape() {
    let (_root, mut session) = workspace(&["a", "b"], &[]);
    send(&mut session, &[Action::TogglePreview, Action::Down]);
    assert_eq!(session.mode(), Mode::Preview);
    assert_eq!(current_name(&session), "b");
    send(&mut session, &[Action::Escape]);
    assert_eq!(session.mode(), Mode::Browse);
}
