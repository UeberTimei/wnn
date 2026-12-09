use std::path::Path;

use wnn_opener::quote_argument;

/// Builds the command line that runs `script`; anything but `.exe` and `.ps1` goes through `cmd`, which honours file associations.
pub fn command_line(script: &Path, arguments: &[&str]) -> String {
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
        "exe" | "com" => words(&[]),
        "ps1" => words(&[
            "powershell",
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
        ]),
        _ => words(&["cmd", "/d", "/c", "call"]),
    }
}

fn extension(script: &str) -> String {
    wnn_text::file_name(Path::new(script))
        .and_then(|name| wnn_text::split_extension(name).1)
        .map(str::to_ascii_lowercase)
        .unwrap_or_default()
}
