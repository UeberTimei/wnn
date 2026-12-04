use std::fs;
use std::path::Path;

use tempfile::TempDir;
use wnn_session::{Action, Session};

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

pub fn send(session: &mut Session, actions: &[Action]) {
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
