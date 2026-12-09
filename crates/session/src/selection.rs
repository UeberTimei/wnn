use std::path::{Path, PathBuf};

/// Kept sorted so membership checks stay logarithmic on very large selections.
#[derive(Debug, Clone, Default)]
pub struct Selection {
    paths: Vec<PathBuf>,
}

impl Selection {
    pub fn contains(&self, path: &Path) -> bool {
        self.position(path).is_ok()
    }

    pub fn len(&self) -> usize {
        self.paths.len()
    }

    pub fn is_empty(&self) -> bool {
        self.paths.is_empty()
    }

    pub fn to_vec(&self) -> Vec<PathBuf> {
        self.paths.clone()
    }

    pub(crate) fn toggle(&mut self, path: PathBuf) {
        match self.position(&path) {
            Ok(index) => {
                self.paths.remove(index);
            }
            Err(index) => self.paths.insert(index, path),
        }
    }

    pub(crate) fn remove(&mut self, path: &Path) {
        if let Ok(index) = self.position(path) {
            self.paths.remove(index);
        }
    }

    pub(crate) fn extend(&mut self, paths: impl IntoIterator<Item = PathBuf>) {
        self.paths.extend(paths);
        self.paths
            .sort_unstable_by(|a, b| a.as_os_str().cmp(b.as_os_str()));
        self.paths.dedup_by(|a, b| a.as_os_str() == b.as_os_str());
    }

    pub(crate) fn clear(&mut self) {
        self.paths.clear();
    }

    fn position(&self, path: &Path) -> Result<usize, usize> {
        self.paths
            .binary_search_by(|candidate| candidate.as_os_str().cmp(path.as_os_str()))
    }
}
