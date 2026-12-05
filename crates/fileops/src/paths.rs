use std::ffi::OsStr;
use std::io;
use std::path::{Component, Path, PathBuf};

use wnn_text::lowercase;
use wnn_win32::full_path;

use crate::error::{OpError, Result};

pub fn file_name(path: &Path) -> Result<&OsStr> {
    path.file_name()
        .ok_or_else(|| OpError::InvalidName(path.to_string_lossy().into_owned()))
}

pub fn is_inside(dir: &Path, ancestor: &Path) -> bool {
    match (folded(dir), folded(ancestor)) {
        (Ok(dir), Ok(ancestor)) => dir.starts_with(ancestor),
        _ => false,
    }
}

fn folded(path: &Path) -> io::Result<PathBuf> {
    let full = full_path(path)?;
    Ok(PathBuf::from(lowercase(&full.to_string_lossy())))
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

pub fn validate_relative(name: &str) -> Result<&Path> {
    let path = Path::new(name.trim());
    let is_relative = path.components().next().is_some()
        && path
            .components()
            .all(|component| matches!(component, Component::Normal(_)));
    is_relative
        .then_some(path)
        .ok_or_else(|| OpError::InvalidName(name.to_string()))
}
