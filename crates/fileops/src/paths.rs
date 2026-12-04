use std::ffi::OsStr;
use std::path::{Component, Path};

use crate::error::{OpError, Result};

pub fn file_name(path: &Path) -> Result<&OsStr> {
    path.file_name()
        .ok_or_else(|| OpError::InvalidName(path.display().to_string()))
}

pub fn is_inside(dir: &Path, ancestor: &Path) -> bool {
    match (dir.canonicalize(), ancestor.canonicalize()) {
        (Ok(dir), Ok(ancestor)) => dir.starts_with(ancestor),
        _ => false,
    }
}

pub fn validate_file_name(name: &str) -> Result<&str> {
    let name = name.trim();
    let is_plain = !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\']);
    is_plain
        .then_some(name)
        .ok_or_else(|| OpError::InvalidName(name.to_string()))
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
