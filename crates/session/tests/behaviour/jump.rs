use wnn_session::{Action, Mode};

use crate::support::{current_name, send, workspace};

const FILES: [&str; 6] = ["a", "b", "c", "d", "e", "f"];

fn jump(count: &str, direction: char) -> (tempfile::TempDir, wnn_session::Session) {
    let (root, mut session) = workspace(&FILES, &[]);
    send(&mut session, &[Action::StartJump]);
    count
        .chars()
        .chain([direction])
        .for_each(|key| session.apply(Action::Char(key)));
    (root, session)
}

#[test]
fn a_count_then_j_moves_down_by_that_many_rows() {
    let (_root, session) = jump("3", 'j');
    assert_eq!(current_name(&session), "d");
    assert_eq!(session.mode(), Mode::Browse);
}

#[test]
fn a_count_then_k_moves_up_by_that_many_rows() {
    let (_root, mut session) = workspace(&FILES, &[]);
    send(&mut session, &[Action::Last, Action::StartJump]);
    ["2", "k"]
        .iter()
        .flat_map(|keys| keys.chars())
        .for_each(|key| session.apply(Action::Char(key)));
    assert_eq!(current_name(&session), "d");
}

#[test]
fn without_a_count_the_jump_is_one_row() {
    let (_root, session) = jump("", 'j');
    assert_eq!(current_name(&session), "b");
}

#[test]
fn an_oversized_count_stops_at_the_last_row() {
    let (_root, session) = jump("99", 'j');
    assert_eq!(current_name(&session), "f");
}

#[test]
fn another_key_cancels_the_jump() {
    let (_root, mut session) = workspace(&FILES, &[]);
    send(&mut session, &[Action::StartJump, Action::Cancel]);
    assert_eq!(session.mode(), Mode::Browse);
    assert_eq!(current_name(&session), "a");
}
