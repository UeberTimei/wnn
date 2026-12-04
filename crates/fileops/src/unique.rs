use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};

pub fn unique_destination(dir: &Path, name: &OsStr) -> PathBuf {
    let direct = dir.join(name);
    if !is_taken(&direct) {
        return direct;
    }
    (1u32..)
        .map(|attempt| dir.join(numbered(name, attempt)))
        .find(|candidate| !is_taken(candidate))
        .unwrap_or(direct)
}

fn is_taken(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

fn numbered(name: &OsStr, attempt: u32) -> OsString {
    let path = Path::new(name);
    let mut numbered = path.file_stem().unwrap_or(name).to_os_string();
    numbered.push(format!(" ({attempt})"));
    if let Some(extension) = path.extension() {
        numbered.push(".");
        numbered.push(extension);
    }
    numbered
}
