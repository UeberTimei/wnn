use crate::entry::Entry;

const EXECUTABLE_EXTENSIONS: [&str; 6] = ["exe", "com", "bat", "cmd", "ps1", "msi"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Directory,
    Symlink,
    Executable,
    Hidden,
    Regular,
}

impl Entry {
    pub fn class(&self) -> Class {
        if self.is_symlink {
            Class::Symlink
        } else if self.is_dir() {
            Class::Directory
        } else if self.is_executable() {
            Class::Executable
        } else if self.hidden {
            Class::Hidden
        } else {
            Class::Regular
        }
    }

    fn is_executable(&self) -> bool {
        self.extension().is_some_and(|extension| {
            EXECUTABLE_EXTENSIONS
                .iter()
                .any(|known| known.eq_ignore_ascii_case(extension))
        })
    }
}
