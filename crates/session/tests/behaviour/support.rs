use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use tempfile::TempDir;
use wnn_session::{Action, Session};
use wnn_win32::set_clipboard_paths;

pub fn workspace(files: &[&str], dirs: &[&str]) -> (TempDir, Session) {
    let root = tempfile::tempdir().unwrap();
    dirs.iter()
        .for_each(|dir| fs::create_dir_all(root.path().join(dir)).unwrap());
    files
        .iter()
        .for_each(|file| fs::write(root.path().join(file), "x").unwrap());
    let session = Session::new(root.path().to_path_buf()).unwrap();
    (root, session)
}

/// The system clipboard is shared by every test in this process, so sessions take turns.
static CLIPBOARD: Mutex<()> = Mutex::new(());

pub fn send(session: &mut Session, actions: &[Action]) {
    let _turn = CLIPBOARD.lock().unwrap_or_else(PoisonError::into_inner);
    actions.iter().for_each(|action| session.apply(*action));
}

pub fn send_with_clipboard(session: &mut Session, clipboard: &[PathBuf], actions: &[Action]) {
    let _turn = CLIPBOARD.lock().unwrap_or_else(PoisonError::into_inner);
    set_clipboard_paths(clipboard);
    actions.iter().for_each(|action| session.apply(*action));
}

pub fn type_text(session: &mut Session, text: &str) {
    text.chars()
        .for_each(|symbol| session.apply(Action::Char(symbol)));
}

pub fn names(session: &Session) -> Vec<String> {
    session
        .context()
        .entries()
        .iter()
        .map(|entry| entry.name.clone())
        .collect()
}

pub fn current_name(session: &Session) -> String {
    session.context().current().unwrap().name.clone()
}

pub fn exists(root: &Path, relative: &str) -> bool {
    root.join(relative).exists()
}
