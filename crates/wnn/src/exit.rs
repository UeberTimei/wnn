use std::io;
use std::path::Path;

use wnn_session::Exit;
use wnn_win32::write_file;

/// Shell integration: a plain quit leaves the file alone, a quit-and-cd writes the directory.
pub fn record(cd_file: Option<&Path>, exit: &Exit) -> io::Result<()> {
    match (cd_file, exit) {
        (Some(file), Exit::ChangeDir(dir)) => write_file(file, dir.to_string_lossy().as_bytes()),
        _ => Ok(()),
    }
}
