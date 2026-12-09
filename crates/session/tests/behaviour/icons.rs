use wnn_session::Action;

use crate::support::{send, workspace};

#[test]
fn toggle_icons_flips_the_setting() {
    let (_root, mut session) = workspace(&["a"], &[]);
    assert!(!session.context().icons());
    send(&mut session, &[Action::ToggleIcons]);
    assert!(session.context().icons());
    send(&mut session, &[Action::ToggleIcons]);
    assert!(!session.context().icons());
}
