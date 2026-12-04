use std::ffi::OsString;
use std::io;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;

use crate::kernel32::GetFullPathNameW;
use crate::wide::wide;

/// Absolute form of `path` without touching the file system.
pub fn full_path(path: &Path) -> io::Result<PathBuf> {
    let source = wide(path);
    let mut buffer = vec![0u16; 512];
    loop {
        let needed = unsafe {
            GetFullPathNameW(
                source.as_ptr(),
                buffer.len() as u32,
                buffer.as_mut_ptr(),
                null_mut(),
            )
        } as usize;
        match needed {
            0 => return Err(io::Error::last_os_error()),
            length if length < buffer.len() => {
                return Ok(PathBuf::from(OsString::from_wide(&buffer[..length])));
            }
            length => buffer.resize(length + 1, 0),
        }
    }
}
