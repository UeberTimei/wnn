use wnn_session::{Action, Effect, Mode, PromptKind};

use crate::support::{current_name, exists, send, type_text, workspace};

#[test]
fn new_prompt_creates_a_file_and_focuses_it() {
    let (root, mut session) = workspace(&["a"], &[]);
    send(&mut session, &[Action::StartNew]);
    assert_eq!(session.mode(), Mode::Prompt(PromptKind::New));
    type_text(&mut session, "zzz.txt");
    send(&mut session, &[Action::Submit]);
    assert!(exists(root.path(), "zzz.txt"));
    assert_eq!(current_name(&session), "zzz.txt");
    assert_eq!(session.mode(), Mode::Browse);
}

#[test]
fn rename_prompt_starts_with_the_current_name() {
    let (root, mut session) = workspace(&["old"], &[]);
    send(&mut session, &[Action::StartRename]);
    assert_eq!(session.input().text(), "old");
    send(&mut session, &[Action::Backspace; 3]);
    type_text(&mut session, "new");
    send(&mut session, &[Action::Submit]);
    assert!(exists(root.path(), "new") && !exists(root.path(), "old"));
    assert_eq!(current_name(&session), "new");
}

#[test]
fn cancelled_prompt_changes_nothing() {
    let (root, mut session) = workspace(&["keep"], &[]);
    send(&mut session, &[Action::StartRename]);
    type_text(&mut session, "x");
    send(&mut session, &[Action::Cancel]);
    assert!(exists(root.path(), "keep"));
    assert_eq!(session.mode(), Mode::Browse);
}

#[test]
fn open_with_hands_the_command_to_the_terminal_layer() {
    let (root, mut session) = workspace(&["doc.txt"], &[]);
    send(&mut session, &[Action::StartOpenWith]);
    type_text(&mut session, "notepad");
    send(&mut session, &[Action::Submit]);
    assert_eq!(
        session.take_effect(),
        Some(Effect::OpenWith {
            command: "notepad".to_string(),
            path: root.path().join("doc.txt"),
        })
    );
}

#[test]
fn failed_creation_reports_a_status_message() {
    let (_root, mut session) = workspace(&["a"], &[]);
    send(&mut session, &[Action::StartNew]);
    type_text(&mut session, "a");
    send(&mut session, &[Action::Submit]);
    assert!(session.status().unwrap().contains("already exists"));
}
