use std::path::{Path, PathBuf};

use wnn_text::{decimal, join, split_extension};

use wnn_win32 as win32;

pub fn unique_destination(dir: &Path, name: &str) -> PathBuf {
    let direct = join(dir, name);
    if !is_taken(&direct) {
        return direct;
    }
    (1u32..)
        .map(|attempt| join(dir, numbered(name, attempt)))
        .find(|candidate| !is_taken(candidate))
        .unwrap_or(direct)
}

fn is_taken(path: &Path) -> bool {
    win32::exists(path)
}

fn numbered(name: &str, attempt: u32) -> String {
    let (stem, extension) = split_extension(name);
    let suffix = [" (", &decimal(u64::from(attempt)), ")"].concat();
    extension.map_or_else(
        || [stem, &suffix].concat(),
        |extension| [stem, &suffix, ".", extension].concat(),
    )
}
