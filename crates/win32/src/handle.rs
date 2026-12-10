use std::io;
use std::path::Path;
use std::ptr::{null, null_mut};

use crate::check::check;
use crate::kernel32::{CloseHandle, CreateFileW, ReadFile, WriteFile};
use crate::layouts::Handle;
use crate::wide::wide;

pub(crate) const INVALID_HANDLE: Handle = -1;
const GENERIC_READ: u32 = 0x8000_0000;
const GENERIC_WRITE: u32 = 0x4000_0000;
const ATTRIBUTE_NORMAL: u32 = 0x80;

pub(crate) const OPEN_EXISTING: u32 = 3;
pub(crate) const CREATE_NEW: u32 = 1;
pub(crate) const CREATE_ALWAYS: u32 = 2;
pub(crate) const SHARE_READ: u32 = 1;
pub(crate) const SHARE_NONE: u32 = 0;
const SHARE_ALL: u32 = 0x7;
const BACKUP_SEMANTICS: u32 = 0x0200_0000;
const SHARE_WRITE: u32 = 2;

pub(crate) fn open_for_write(path: &Path, share: u32, disposition: u32) -> io::Result<Handle> {
    open(path, GENERIC_WRITE, share, disposition, ATTRIBUTE_NORMAL)
}

pub(crate) fn open_for_read(path: &Path) -> io::Result<Handle> {
    open(
        path,
        GENERIC_READ,
        SHARE_READ,
        OPEN_EXISTING,
        ATTRIBUTE_NORMAL,
    )
}

pub(crate) fn open_directory(path: &Path) -> io::Result<Handle> {
    open(path, 0, SHARE_ALL, OPEN_EXISTING, BACKUP_SEMANTICS)
}

pub(crate) fn open_console_input() -> io::Result<Handle> {
    open(
        Path::new("CONIN$"),
        GENERIC_READ | GENERIC_WRITE,
        SHARE_READ | SHARE_WRITE,
        OPEN_EXISTING,
        ATTRIBUTE_NORMAL,
    )
}

fn open(path: &Path, access: u32, share: u32, disposition: u32, flags: u32) -> io::Result<Handle> {
    let handle = unsafe {
        CreateFileW(
            wide(path).as_ptr(),
            access,
            share,
            null(),
            disposition,
            flags,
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

pub(crate) fn read_all(handle: Handle, limit: usize) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 512];
    loop {
        let mut read = 0;
        let result = unsafe {
            ReadFile(
                handle,
                chunk.as_mut_ptr(),
                chunk.len() as u32,
                &mut read,
                null_mut(),
            )
        };
        check(result)?;
        if read == 0 || bytes.len() >= limit {
            return Ok(bytes);
        }
        bytes.extend_from_slice(&chunk[..read as usize]);
    }
}
