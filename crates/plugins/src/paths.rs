use std::path::PathBuf;

/// Accepts Windows paths and the `/c/dir` form POSIX shells on Windows print.
pub fn absolute_path(text: &str) -> Option<PathBuf> {
    let converted = drive_form(text).unwrap_or_else(|| text.to_string());
    let path = PathBuf::from(converted.replace('/', "\\"));
    path.is_absolute().then_some(path)
}

fn drive_form(text: &str) -> Option<String> {
    let mut symbols = text.strip_prefix('/')?.chars();
    let drive = symbols.next().filter(char::is_ascii_alphabetic)?;
    let tail = symbols.as_str();
    if !(tail.is_empty() || tail.starts_with('/')) {
        return None;
    }
    let tail = if tail.is_empty() { "/" } else { tail };
    Some([&drive.to_ascii_uppercase().to_string(), ":", tail].concat())
}
