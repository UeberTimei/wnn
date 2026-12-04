use std::io;
use std::path::Path;

use wnn_win32::{spawn, CREATE_NO_WINDOW};

use crate::quoting::command_line;

/// Opens `path` with the operating system's default application without waiting for it.
pub fn open_default(path: &Path) -> io::Result<()> {
    let target = path.to_string_lossy();
    let line = command_line(["rundll32", "url.dll,FileProtocolHandler", &target]);
    spawn(&line, None, CREATE_NO_WINDOW).map(drop)
}
