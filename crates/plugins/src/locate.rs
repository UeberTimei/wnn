use std::io;
use std::path::{Path, PathBuf};

use wnn_win32::is_file;

const EXTENSIONS: [&str; 5] = ["", ".exe", ".cmd", ".bat", ".ps1"];

/// Finds `plugin` in `directory`, with or without one of the script extensions.
pub fn locate(directory: &Path, plugin: &str) -> io::Result<PathBuf> {
    if plugin.starts_with('!') {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "command plugins are not supported",
        ));
    }
    EXTENSIONS
        .iter()
        .map(|extension| directory.join([plugin, extension].concat()))
        .find(|candidate| is_file(candidate))
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                [plugin, ": plugin not found"].concat(),
            )
        })
}
