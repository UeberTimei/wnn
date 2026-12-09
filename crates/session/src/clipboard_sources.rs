use std::path::PathBuf;

use wnn_win32::{clipboard_text, exists};

/// Existing paths listed one per line on the system clipboard.
pub(crate) fn clipboard_sources() -> Vec<PathBuf> {
    clipboard_text()
        .lines()
        .map(PathBuf::from)
        .filter(|path| exists(path))
        .collect()
}
