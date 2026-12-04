use std::io;
use std::path::Path;

use wnn_win32::spawn;

use crate::command_line::split_command;
use crate::quoting::command_line;
use crate::resolve::resolve_program;

/// Runs `line` (a program plus arguments) to completion in `cwd`, appending `target` as the last argument.
pub fn run_foreground(line: &str, target: Option<&Path>, cwd: &Path) -> io::Result<()> {
    let (program, arguments) =
        split_command(line).ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    let resolved = resolve_program(&program);
    let target = target.map(|path| path.to_string_lossy().into_owned());
    let full_line = command_line(
        std::iter::once(resolved.to_string_lossy().as_ref())
            .chain(arguments.iter().map(String::as_str))
            .chain(target.as_deref()),
    );
    spawn(&full_line, Some(cwd), 0).map(|process| process.wait())
}
