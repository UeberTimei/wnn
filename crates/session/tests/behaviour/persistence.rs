use std::path::PathBuf;

use wnn_session::{Action, Session};

use crate::support::{send, workspace};

fn restart(root: &std::path::Path, state: &std::path::Path) -> Session {
    Session::new(root.to_path_buf())
        .unwrap()
        .persisted_at(state.to_path_buf())
}

fn state_in(dir: &tempfile::TempDir) -> PathBuf {
    dir.path().join("wnn.session")
}

#[test]
fn a_saved_bookmark_survives_a_restart() {
    let (root, session) = workspace(&[], &["alpha"]);
    let state_dir = tempfile::tempdir().unwrap();
    let state = state_in(&state_dir);
    let mut session = session.persisted_at(state.clone());
    send(
        &mut session,
        &[Action::Open, Action::SetBookmark, Action::Char('3')],
    );

    let mut restarted = restart(root.path(), &state);
    send(&mut restarted, &[Action::JumpBookmark, Action::Char('3')]);

    assert!(restarted.context().cwd().ends_with("alpha"));
}

#[test]
fn other_contexts_come_back_where_they_were_left() {
    let (root, session) = workspace(&[], &["alpha"]);
    let state_dir = tempfile::tempdir().unwrap();
    let state = state_in(&state_dir);
    let mut session = session.persisted_at(state.clone());
    send(
        &mut session,
        &[Action::SwitchContext(1), Action::Open, Action::Quit],
    );

    let mut restarted = restart(root.path(), &state);
    restarted.apply(Action::SwitchContext(1));

    assert!(restarted.context().cwd().ends_with("alpha"));
}

#[test]
fn a_missing_state_file_changes_nothing() {
    let (root, _session) = workspace(&[], &["alpha"]);
    let state_dir = tempfile::tempdir().unwrap();

    let restarted = restart(root.path(), &state_in(&state_dir));

    assert_eq!(restarted.context().cwd(), root.path());
}
