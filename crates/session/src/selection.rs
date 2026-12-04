use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default)]
pub struct Selection {
    paths: BTreeSet<PathBuf>,
}

impl Selection {
    pub fn contains(&self, path: &Path) -> bool {
        self.paths.contains(path)
    }

    pub fn len(&self) -> usize {
        self.paths.len()
    }

    pub fn is_empty(&self) -> bool {
        self.paths.is_empty()
    }

    pub fn to_vec(&self) -> Vec<PathBuf> {
        self.paths.iter().cloned().collect()
    }

    pub(crate) fn toggle(&mut self, path: PathBuf) {
        if !self.paths.remove(&path) {
            self.paths.insert(path);
        }
    }

    pub(crate) fn remove(&mut self, path: &Path) {
        self.paths.remove(path);
    }

    pub(crate) fn extend(&mut self, paths: impl IntoIterator<Item = PathBuf>) {
        self.paths.extend(paths);
    }

    pub(crate) fn clear(&mut self) {
        self.paths.clear();
    }
}
