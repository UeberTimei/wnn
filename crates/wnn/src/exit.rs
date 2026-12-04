use std::fs;
use std::io;
use std::path::Path;

use wnn_session::Exit;

/// Shell integration: a plain quit leaves the file alone, a quit-and-cd writes the directory.
pub fn record(cd_file: Option<&Path>, exit: &Exit) -> io::Result<()> {
    match (cd_file, exit) {
        (Some(file), Exit::ChangeDir(dir)) => fs::write(file, dir.to_string_lossy().as_bytes()),
        _ => Ok(()),
    }
}
