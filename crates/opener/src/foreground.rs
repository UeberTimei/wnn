use std::io;
use std::path::Path;
use std::process::Command;

use crate::command_line::split_command;
use crate::resolve::resolve_program;

/// Runs `line` (a program plus arguments) to completion in `cwd`, appending `target` as the last argument.
pub fn run_foreground(line: &str, target: Option<&Path>, cwd: &Path) -> io::Result<()> {
    let (program, arguments) = split_command(line)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "empty command"))?;
    Command::new(resolve_program(&program))
        .args(arguments)
        .args(target)
        .current_dir(cwd)
        .status()
        .map(|_| ())
        .map_err(|error| io::Error::new(error.kind(), format!("{program}: {error}")))
}
