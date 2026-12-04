use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use wnn_text::decimal;

use wnn_win32 as win32;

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
    win32::exists(path)
}

fn numbered(name: &OsStr, attempt: u32) -> OsString {
    let path = Path::new(name);
    let mut numbered = path.file_stem().unwrap_or(name).to_os_string();
    numbered.push([" (", &decimal(u64::from(attempt)), ")"].concat());
    if let Some(extension) = path.extension() {
        numbered.push(".");
        numbered.push(extension);
    }
    numbered
}
