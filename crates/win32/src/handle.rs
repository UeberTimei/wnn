use std::io;
use std::path::Path;
use std::ptr::{null, null_mut};

use crate::check::check;
use crate::kernel32::{CloseHandle, CreateFileW, WriteFile};
use crate::layouts::Handle;
use crate::wide::wide;

const INVALID_HANDLE: Handle = -1;
const GENERIC_WRITE: u32 = 0x4000_0000;
const ATTRIBUTE_NORMAL: u32 = 0x80;

pub(crate) const CREATE_NEW: u32 = 1;
pub(crate) const CREATE_ALWAYS: u32 = 2;
pub(crate) const SHARE_READ: u32 = 1;
pub(crate) const SHARE_NONE: u32 = 0;

pub(crate) fn open_for_write(path: &Path, share: u32, disposition: u32) -> io::Result<Handle> {
    let handle = unsafe {
        CreateFileW(
            wide(path).as_ptr(),
            GENERIC_WRITE,
            share,
            null(),
            disposition,
            ATTRIBUTE_NORMAL,
            0,
        )
    };
    if handle == INVALID_HANDLE {
        Err(io::Error::last_os_error())
    } else {
        Ok(handle)
    }
}

pub(crate) fn close(handle: Handle) {
    unsafe { CloseHandle(handle) };
}

pub(crate) fn write_all(handle: Handle, mut bytes: &[u8]) -> io::Result<()> {
    while !bytes.is_empty() {
        let mut written = 0;
        let result = unsafe {
            WriteFile(
                handle,
                bytes.as_ptr(),
                bytes.len() as u32,
                &mut written,
                null_mut(),
            )
        };
        check(result)?;
        bytes = &bytes[written as usize..];
    }
    Ok(())
}
