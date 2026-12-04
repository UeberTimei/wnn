use std::io;
use std::path::Path;

use crate::check::check;
use crate::kernel32::{GetFileAttributesW, SetFileAttributesW};
use crate::wide::wide;

pub const READONLY: u32 = 0x1;
pub const DIRECTORY: u32 = 0x10;
pub const REPARSE_POINT: u32 = 0x400;

const INVALID_ATTRIBUTES: u32 = u32::MAX;

pub fn attributes(path: &Path) -> io::Result<u32> {
    match unsafe { GetFileAttributesW(wide(path).as_ptr()) } {
        INVALID_ATTRIBUTES => Err(io::Error::last_os_error()),
        found => Ok(found),
    }
}

pub fn exists(path: &Path) -> bool {
    attributes(path).is_ok()
}

pub fn is_file(path: &Path) -> bool {
    attributes(path).is_ok_and(|found| found & DIRECTORY == 0)
}

pub fn set_attributes(path: &Path, attributes: u32) -> io::Result<()> {
    check(unsafe { SetFileAttributesW(wide(path).as_ptr(), attributes) })
}
