use std::io;
use std::path::Path;

use wnn_text::{is_under, lowercase};
use wnn_win32::full_path;

use crate::error::{OpError, Result};

pub fn file_name(path: &Path) -> Result<&str> {
    wnn_text::file_name(path)
        .ok_or_else(|| OpError::InvalidName(path.to_string_lossy().into_owned()))
}

pub fn is_inside(dir: &Path, ancestor: &Path) -> bool {
    match (folded(dir), folded(ancestor)) {
        (Ok(dir), Ok(ancestor)) => is_under(&dir, &ancestor),
        _ => false,
    }
}

fn folded(path: &Path) -> io::Result<String> {
    Ok(lowercase(&full_path(path)?.to_string_lossy()))
}

pub fn validate_file_name(name: &str) -> Result<&str> {
    let name = name.trim();
    let is_plain = !name.is_empty() && name != "." && name != ".." && !name.contains(is_separator);
    is_plain
        .then_some(name)
        .ok_or_else(|| OpError::InvalidName(name.to_string()))
}

fn is_separator(character: char) -> bool {
    matches!(character, '/' | '\\')
}

pub fn validate_relative(name: &str) -> Result<&str> {
    let relative = name.trim();
    let is_relative = relative
        .split(is_separator)
        .all(|part| !part.is_empty() && part != "." && part != ".." && !part.contains(':'));
    is_relative
        .then_some(relative)
        .ok_or_else(|| OpError::InvalidName(name.to_string()))
}
