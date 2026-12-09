use std::fs;

use wnn_session::{Action, Session};

use super::list::render;
use crate::term::Frame;

fn first_row_text(width: usize) -> String {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("note.txt"), "x").unwrap();
    let mut session = Session::new(root.path().to_path_buf()).unwrap();
    session.apply(Action::ToggleDetail);
    let mut frame = Frame::new(width, 3);
    render(&mut frame, 2, &session);
    let row = frame.rows().nth(1).unwrap();
    row.iter().map(|cell| cell.symbol).collect()
}

#[test]
fn wide_terminals_show_the_detail_columns() {
    assert!(first_row_text(80).contains("1B"));
}

#[test]
fn narrow_terminals_show_names_only() {
    let row = first_row_text(30);
    assert!(row.contains("note.txt") && !row.contains("1B"));
}
