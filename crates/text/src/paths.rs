use std::borrow::Cow;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

fn is_separator(symbol: char) -> bool {
    matches!(symbol, '\\' | '/')
}

fn text(path: &Path) -> Option<&str> {
    match path.to_string_lossy() {
        Cow::Borrowed(text) => Some(text),
        Cow::Owned(_) => None,
    }
}

fn root_length(path: &str) -> usize {
    let bytes = path.as_bytes();
    if bytes.get(1) == Some(&b':') {
        return 2 + usize::from(path[2..].starts_with(is_separator));
    }
    if path.starts_with(r"\\") || path.starts_with("//") {
        let mut separators = path[2..].match_indices(is_separator).map(|(at, _)| at + 2);
        return match (separators.next(), separators.next()) {
            (Some(_), Some(end)) => end + 1,
            _ => path.len(),
        };
    }
    usize::from(path.starts_with(is_separator))
}

fn body(path: &str) -> &str {
    path[root_length(path)..].trim_end_matches(is_separator)
}

/// The path without its last component, or `None` for a root.
pub fn parent(path: &Path) -> Option<&Path> {
    let text = text(path)?;
    let root = root_length(text);
    let body = body(text);
    if body.is_empty() {
        return None;
    }
    let kept = &text[..root + body.rfind(is_separator).map_or(0, |at| at + 1)];
    let trimmed = kept.trim_end_matches(is_separator);
    Some(Path::new(if trimmed.len() < root {
        &text[..root]
    } else {
        trimmed
    }))
}

pub fn file_name(path: &Path) -> Option<&str> {
    let name = body(text(path)?).rsplit(is_separator).next()?;
    (!name.is_empty() && name != "..").then_some(name)
}

pub fn root(path: &Path) -> Option<&Path> {
    let text = text(path)?;
    Some(Path::new(&text[..root_length(text)]))
}

/// Splits `name` at its last dot; a leading dot does not start an extension.
pub fn split_extension(name: &str) -> (&str, Option<&str>) {
    name.bytes()
        .rposition(|byte| byte == b'.')
        .filter(|&at| at > 0)
        .and_then(|at| name.split_at_checked(at))
        .map_or((name, None), |(stem, dot)| (stem, dot.get(1..)))
}

pub fn join(directory: &Path, tail: impl AsRef<OsStr>) -> PathBuf {
    let bytes = directory.as_os_str().as_encoded_bytes();
    let needs_separator = bytes
        .last()
        .is_some_and(|last| !matches!(last, b'\\' | b'/' | b':'));
    let mut joined = directory.as_os_str().to_owned();
    if needs_separator {
        joined.push("\\");
    }
    joined.push(tail);
    PathBuf::from(joined)
}

/// Whether `path` equals `ancestor` or lies below it; both must already be normalised.
pub fn is_under(path: &str, ancestor: &str) -> bool {
    let ancestor = ancestor.trim_end_matches(is_separator);
    path.strip_prefix(ancestor)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(is_separator))
}
