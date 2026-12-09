use std::io;
use std::path::{Path, PathBuf};

use wnn_session::Exit;
use wnn_tui::print_line;
use wnn_win32::write_file;

const STDOUT_TARGET: &str = "-";

/// Shell and editor integration: only a quit-and-cd or a pick leaves anything behind.
pub fn record(cd_file: Option<&Path>, pick_file: Option<&Path>, exit: &Exit) -> io::Result<()> {
    match (exit, cd_file, pick_file) {
        (Exit::ChangeDir(dir), Some(file), _) => write_file(file, dir.to_string_lossy().as_bytes()),
        (Exit::Pick(paths), _, Some(target)) => deliver(target, paths),
        _ => Ok(()),
    }
}

fn deliver(target: &Path, paths: &[PathBuf]) -> io::Result<()> {
    let mut text = String::new();
    for path in paths {
        text.push_str(&path.to_string_lossy());
        text.push('\n');
    }
    if target.as_os_str() == STDOUT_TARGET {
        print_line(text.trim_end())
    } else {
        write_file(target, text.as_bytes())
    }
}
