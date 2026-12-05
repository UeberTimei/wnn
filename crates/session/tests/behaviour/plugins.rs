use wnn_session::{Action, Effect, Mode};

use crate::support::{current_name, send, workspace};

#[test]
fn semicolon_then_a_key_requests_that_plugin() {
    let (_dir, mut session) = workspace(&["a.txt"], &[]);
    send(&mut session, &[Action::StartPlugin]);
    assert_eq!(session.mode(), Mode::Plugin);
    session.apply(Action::Char('f'));
    assert_eq!(session.mode(), Mode::Browse);
    assert_eq!(session.take_effect(), Some(Effect::Plugin('f')));
}

#[test]
fn cancelling_the_plugin_key_returns_to_browsing() {
    let (_dir, mut session) = workspace(&["a.txt"], &[]);
    send(&mut session, &[Action::StartPlugin, Action::Cancel]);
    assert_eq!(session.mode(), Mode::Browse);
    assert_eq!(session.take_effect(), None);
}

#[test]
fn clearing_the_selection_empties_it() {
    let (_dir, mut session) = workspace(&["a.txt"], &[]);
    send(&mut session, &[Action::SelectAll]);
    session.clear_selection();
    assert!(session.selection().is_empty());
}

#[test]
fn open_path_focuses_the_file_and_requests_opening() {
    let (dir, mut session) = workspace(&["a.txt", "b.txt"], &[]);
    let target = dir.path().join("b.txt");
    session.open_path(&target);
    assert_eq!(current_name(&session), "b.txt");
    assert_eq!(session.take_effect(), Some(Effect::OpenDefault(target)));
}
