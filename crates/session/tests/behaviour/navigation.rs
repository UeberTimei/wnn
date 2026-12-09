use wnn_session::{Action, Effect, Exit};

use crate::support::{current_name, names, send, workspace};

#[test]
fn lists_directories_before_files() {
    let (_root, session) = workspace(&["b.txt", "a.txt"], &["zdir"]);
    assert_eq!(names(&session), ["zdir", "a.txt", "b.txt"]);
}

#[test]
fn cursor_moves_and_stays_inside_the_list() {
    let (_root, mut session) = workspace(&["a", "b", "c"], &[]);
    send(&mut session, &[Action::Down, Action::Down, Action::Down]);
    assert_eq!(current_name(&session), "c");
    send(&mut session, &[Action::First]);
    assert_eq!(current_name(&session), "a");
    send(&mut session, &[Action::Up, Action::Last]);
    assert_eq!(current_name(&session), "c");
}

#[test]
fn entering_and_leaving_a_directory_restores_the_cursor() {
    let (root, mut session) = workspace(&["inner/file"], &["inner", "other"]);
    send(&mut session, &[Action::Open]);
    assert_eq!(session.context().cwd(), root.path().join("inner"));
    send(&mut session, &[Action::Parent]);
    assert_eq!(session.context().cwd(), root.path());
    assert_eq!(current_name(&session), "inner");
}

#[test]
fn back_returns_to_the_previous_directory() {
    let (root, mut session) = workspace(&[], &["a"]);
    send(&mut session, &[Action::Open, Action::Back]);
    assert_eq!(session.context().cwd(), root.path());
}

#[test]
fn opening_a_file_requests_the_default_application() {
    let (root, mut session) = workspace(&["doc.txt"], &[]);
    send(&mut session, &[Action::Open]);
    assert_eq!(
        session.take_effect(),
        Some(Effect::OpenDefault(root.path().join("doc.txt")))
    );
}

#[test]
fn contexts_keep_independent_locations() {
    let (root, mut session) = workspace(&[], &["a"]);
    send(&mut session, &[Action::Open, Action::SwitchContext(1)]);
    assert_eq!(session.context().cwd(), root.path());
    send(&mut session, &[Action::SwitchContext(0)]);
    assert_eq!(session.context().cwd(), root.path().join("a"));
}

#[test]
fn quit_to_cwd_reports_the_working_directory() {
    let (root, mut session) = workspace(&[], &["a"]);
    send(&mut session, &[Action::Open, Action::QuitToCwd]);
    assert_eq!(
        session.exit(),
        Some(&Exit::ChangeDir(root.path().join("a")))
    );
}

#[test]
fn bookmarks_jump_back_to_a_saved_directory() {
    let (root, mut session) = workspace(&[], &["a"]);
    send(&mut session, &[Action::SetBookmark, Action::Char('1')]);
    send(&mut session, &[Action::Open]);
    send(&mut session, &[Action::JumpBookmark, Action::Char('1')]);
    assert_eq!(session.context().cwd(), root.path());
}

#[test]
fn hidden_entries_appear_only_when_toggled() {
    let (_root, mut session) = workspace(&[".hidden", "shown"], &[]);
    assert_eq!(names(&session), ["shown"]);
    send(&mut session, &[Action::ToggleHidden]);
    assert_eq!(names(&session), [".hidden", "shown"]);
}

#[test]
fn edit_text_mode_opens_text_files_in_the_editor() {
    let (root, mut session) = workspace(&["doc.txt"], &[]);
    session.edit_text_files(true);
    send(&mut session, &[Action::Open]);
    assert_eq!(
        session.take_effect(),
        Some(Effect::Edit(root.path().join("doc.txt")))
    );
}
