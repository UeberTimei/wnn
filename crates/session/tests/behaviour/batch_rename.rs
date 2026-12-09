use wnn_session::{Action, Effect};

use crate::support::{names, send, workspace};

#[test]
fn batch_rename_offers_every_entry_when_nothing_is_selected() {
    let (root, mut session) = workspace(&["a", "b"], &[]);
    send(&mut session, &[Action::StartBatchRename]);
    assert_eq!(
        session.take_effect(),
        Some(Effect::BatchRename(vec![
            root.path().join("a"),
            root.path().join("b")
        ]))
    );
}

#[test]
fn finishing_renames_only_the_lines_that_changed() {
    let (root, mut session) = workspace(&["a", "b"], &[]);
    let paths = [root.path().join("a"), root.path().join("b")];
    session.finish_batch_rename(&paths, "a\nbeta\n");
    assert_eq!(names(&session), ["a", "beta"]);
}

#[test]
fn a_changed_line_count_renames_nothing() {
    let (root, mut session) = workspace(&["a", "b"], &[]);
    let paths = [root.path().join("a"), root.path().join("b")];
    session.finish_batch_rename(&paths, "x\n");
    assert_eq!(names(&session), ["a", "b"]);
}
