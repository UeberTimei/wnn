use std::fs;

use wnn_session::{Action, Session};

use crate::support::{send, workspace};

fn finish_scan(session: &mut Session) {
    while {
        session.poll_usage();
        session.is_scanning()
    } {}
}

fn size_of(session: &Session, name: &str) -> u64 {
    let entries = session.context().entries();
    entries
        .iter()
        .find(|entry| entry.name == name)
        .unwrap()
        .size
}

#[test]
fn usage_mode_fills_directory_sizes_in_the_background() {
    let (root, mut session) = workspace(&[], &["big"]);
    fs::write(root.path().join("big/data"), [0u8; 40]).unwrap();

    send(&mut session, &[Action::ToggleUsage]);
    assert!(session.context().current().unwrap().measuring);

    finish_scan(&mut session);
    assert_eq!(size_of(&session, "big"), 40);
    assert!(!session.context().current().unwrap().measuring);
}

#[test]
fn cycling_the_basis_rescans_with_block_sizes() {
    let (root, mut session) = workspace(&[], &["big"]);
    fs::write(root.path().join("big/data"), [0u8; 40]).unwrap();

    send(&mut session, &[Action::ToggleUsage, Action::CycleSizeBasis]);
    finish_scan(&mut session);

    assert_eq!(size_of(&session, "big"), 4096);
    assert_eq!(session.status(), Some("sizes: block"));
}

#[test]
fn leaving_usage_mode_stops_the_scan() {
    let (_root, mut session) = workspace(&[], &["a", "b"]);
    send(&mut session, &[Action::ToggleUsage, Action::ToggleUsage]);
    session.poll_usage();
    assert!(!session.is_scanning());
}
