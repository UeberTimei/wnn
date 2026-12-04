use std::io;
use std::path::{Path, PathBuf};

use wnn_session::Session;

use crate::cli::Options;
use crate::exit::record;

pub fn run(options: &Options) -> io::Result<()> {
    let session = Session::new(start_directory(options.start.as_deref())?)?;
    let exit = wnn_tui::run(session)?;
    record(options.cd_file.as_deref(), &exit)
}

fn start_directory(requested: Option<&Path>) -> io::Result<PathBuf> {
    match requested {
        Some(path) => std::path::absolute(path),
        None => std::env::current_dir(),
    }
}
