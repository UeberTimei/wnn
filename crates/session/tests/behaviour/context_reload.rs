use std::fs;

use wnn_session::Action;

use crate::support::{names, send, workspace};

#[test]
fn switching_to_a_changed_directory_rereads_it() {
    let (root, mut session) = workspace(&["a.txt"], &[]);
    send(&mut session, &[Action::SwitchContext(1)]);
    fs::write(root.path().join("b.txt"), "x").unwrap();
    send(&mut session, &[Action::SwitchContext(0)]);
    assert_eq!(names(&session), ["a.txt", "b.txt"]);
}
