use std::io;
use std::path::Path;

use wnn_opener::quote_argument;

use crate::shell::posix_shell;

/// Builds the command line that runs `script`, picking the interpreter from its extension.
pub fn command_line(script: &Path, arguments: &[&str]) -> io::Result<String> {
    let script = script.to_string_lossy();
    let words = |prefix: &[&str]| -> String {
        prefix
            .iter()
            .copied()
            .chain(std::iter::once(script.as_ref()))
            .chain(arguments.iter().copied())
            .map(quote_argument)
            .collect::<Vec<_>>()
            .join(" ")
    };
    match extension(&script).as_str() {
        "exe" | "com" => Ok(words(&[])),
        "cmd" | "bat" => Ok(words(&["cmd", "/d", "/c", "call"])),
        "ps1" => Ok(words(&[
            "powershell",
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
        ])),
        _ => {
            let shell = posix_shell()?;
            Ok(words(&[&shell.to_string_lossy()]))
        }
    }
}

fn extension(script: &str) -> String {
    Path::new(script)
        .extension()
        .map(|extension| extension.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default()
}
