use std::io;
use std::path::{Path, PathBuf};

use wnn_session::{state_file, Session};
use wnn_win32::{full_path, take_piped_stdin};

use crate::cli::Options;
use crate::exit::record;

pub fn run(options: &Options) -> io::Result<()> {
    let session = Session::new(start_directory(options.start.as_deref())?)?;
    let mut session = match state_file() {
        Some(file) => session.persisted_at(file),
        None => session,
    };
    session.edit_text_files(options.edit_text);
    if options.pick.is_some() {
        session.enable_picker();
    }
    if let Some(piped) = take_piped_stdin() {
        session.list(std::str::from_utf8(&piped).unwrap_or_default());
    }
    let exit = wnn_tui::run(session)?;
    record(options.cd_file.as_deref(), options.pick.as_deref(), &exit)
}

pub(crate) fn start_directory(requested: Option<&Path>) -> io::Result<PathBuf> {
    let start = requested.unwrap_or_else(|| Path::new("."));
    wnn_win32::create_dir_all(start)?;
    full_path(start)
}
