use wnn_session::{Action, Mode, PromptKind};

use crate::support::{send, workspace};

#[test]
fn the_remote_key_opens_a_host_prompt() {
    let (_root, mut session) = workspace(&["a"], &[]);
    send(&mut session, &[Action::StartRemote]);
    assert_eq!(session.mode(), Mode::Prompt(PromptKind::Remote));
}

#[test]
fn cancelling_the_prompt_stays_in_place() {
    let (_root, mut session) = workspace(&["a"], &[]);
    let before = session.context().cwd().to_path_buf();
    send(&mut session, &[Action::StartRemote, Action::Cancel]);
    assert_eq!(session.mode(), Mode::Browse);
    assert_eq!(session.context().cwd(), before);
}

#[test]
fn an_empty_host_goes_nowhere() {
    let (_root, mut session) = workspace(&["a"], &[]);
    let before = session.context().cwd().to_path_buf();
    send(&mut session, &[Action::StartRemote, Action::Submit]);
    assert_eq!(session.mode(), Mode::Browse);
    assert_eq!(session.context().cwd(), before);
    assert_eq!(session.status(), None);
}
