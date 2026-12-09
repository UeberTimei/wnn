use std::path::{Path, PathBuf};

use wnn_win32::exists;

pub const BOOKMARK_SLOTS: usize = 10;

#[derive(Debug, Clone, Default)]
pub struct Bookmarks {
    slots: [Option<PathBuf>; BOOKMARK_SLOTS],
}

impl Bookmarks {
    pub fn slots(&self) -> impl Iterator<Item = Option<&Path>> {
        self.slots.iter().map(Option::as_deref)
    }

    pub fn restore(&mut self, saved: &[Option<PathBuf>]) {
        self.slots
            .iter_mut()
            .zip(saved)
            .for_each(|(slot, path)| slot.clone_from(path));
    }

    pub fn set(&mut self, key: char, path: PathBuf) -> bool {
        let slot = key
            .to_digit(10)
            .and_then(|digit| self.slots.get_mut(digit as usize));
        slot.map(|slot| *slot = Some(path)).is_some()
    }

    /// Digits name saved slots; ASCII letters name drive roots such as `C:\`.
    pub fn resolve(&self, key: char) -> Option<PathBuf> {
        if let Some(digit) = key.to_digit(10) {
            self.slots.get(digit as usize).cloned().flatten()
        } else if key.is_ascii_alphabetic() {
            drive_root(key)
        } else {
            None
        }
    }
}

fn drive_root(letter: char) -> Option<PathBuf> {
    let mut root = String::from(letter.to_ascii_uppercase());
    root.push_str(":\\");
    let root = PathBuf::from(root);
    exists(&root).then_some(root)
}
