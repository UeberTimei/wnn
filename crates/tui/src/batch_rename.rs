use std::path::{Path, PathBuf};

use wnn_opener::editor_line;
use wnn_session::Session;
use wnn_text::describe_io;
use wnn_win32::{read_file, write_file};

use crate::effects::foreground;

pub fn batch_rename(session: &mut Session, paths: &[PathBuf]) -> Result<(), String> {
    let listing = wnn_text::join(
        Path::new(&std::env::var_os("TEMP").unwrap_or_default()),
        "wnn-names.txt",
    );
    let mut names = Vec::new();
    for name in paths.iter().filter_map(|path| wnn_text::file_name(path)) {
        names.extend_from_slice(name.as_bytes());
        names.push(b'\n');
    }
    write_file(&listing, &names).map_err(|error| describe_io(&error))?;
    let cwd = session.context().cwd().to_path_buf();
    foreground(&editor_line(), Some(&listing), &cwd)?;
    let edited = read_file(&listing).map_err(|error| describe_io(&error))?;
    session.finish_batch_rename(paths, std::str::from_utf8(&edited).unwrap_or_default());
    Ok(())
}
