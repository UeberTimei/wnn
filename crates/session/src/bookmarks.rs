use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Default)]
pub struct Bookmarks {
    slots: BTreeMap<char, PathBuf>,
}

impl Bookmarks {
    pub fn set(&mut self, key: char, path: PathBuf) -> bool {
        let is_slot = key.is_ascii_digit();
        if is_slot {
            self.slots.insert(key, path);
        }
        is_slot
    }

    /// Digits name saved slots; ASCII letters name drive roots such as `C:\`.
    pub fn resolve(&self, key: char) -> Option<PathBuf> {
        if key.is_ascii_digit() {
            self.slots.get(&key).cloned()
        } else if key.is_ascii_alphabetic() {
            drive_root(key)
        } else {
            None
        }
    }
}

fn drive_root(letter: char) -> Option<PathBuf> {
    let root = PathBuf::from(format!("{}:\\", letter.to_ascii_uppercase()));
    root.exists().then_some(root)
}
