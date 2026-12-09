use std::io;
use std::path::{Path, PathBuf};

use wnn_session::Session;
use wnn_win32::full_path;

use crate::cli::Options;
use crate::exit::record;

pub fn run(options: &Options) -> io::Result<()> {
    let mut session = Session::new(start_directory(options.start.as_deref())?)?;
    if options.pick.is_some() {
        session.enable_picker();
    }
    let exit = wnn_tui::run(session)?;
    record(options.cd_file.as_deref(), options.pick.as_deref(), &exit)
}

fn start_directory(requested: Option<&Path>) -> io::Result<PathBuf> {
    full_path(requested.unwrap_or_else(|| Path::new(".")))
}
