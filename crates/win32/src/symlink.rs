use std::io;
use std::path::Path;

use crate::attributes::{attributes, DIRECTORY};
use crate::check::check;
use crate::kernel32::CreateSymbolicLinkW;
use crate::wide::wide;

const ALLOW_UNPRIVILEGED: u32 = 2;
const TARGET_IS_DIRECTORY: u32 = 1;

pub fn symlink(link: &Path, target: &Path) -> io::Result<()> {
    let is_directory = attributes(target)? & DIRECTORY != 0;
    let flags = ALLOW_UNPRIVILEGED | (u32::from(is_directory) * TARGET_IS_DIRECTORY);
    check(i32::from(unsafe {
        CreateSymbolicLinkW(wide(link).as_ptr(), wide(target).as_ptr(), flags)
    }))
}
