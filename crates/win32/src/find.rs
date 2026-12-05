use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use crate::kernel32::{FindClose, FindFirstFileW, FindNextFileW};
use crate::layouts::{FindData, Handle};

const INVALID_HANDLE: Handle = -1;

/// One directory record exactly as the OS reports it.
pub struct Found {
    pub name: String,
    pub attributes: u32,
    pub size: u64,
    pub written: u64,
    pub accessed: u64,
    pub created: u64,
}

impl Found {
    fn from_data(data: &FindData) -> Self {
        let length = data.name.iter().position(|&unit| unit == 0).unwrap_or(0);
        Self {
            name: String::from_utf16_lossy(&data.name[..length]),
            attributes: data.attributes,
            size: join(data.size_high, data.size_low),
            written: join(data.written[1], data.written[0]),
            accessed: join(data.accessed[1], data.accessed[0]),
            created: join(data.created[1], data.created[0]),
        }
    }

    fn is_dot(&self) -> bool {
        self.name == "." || self.name == ".."
    }
}

fn join(high: u32, low: u32) -> u64 {
    u64::from(high) << 32 | u64::from(low)
}

pub fn find_all(dir: &Path) -> io::Result<Vec<Found>> {
    let pattern: Vec<u16> = dir
        .as_os_str()
        .encode_wide()
        .chain("\\*\0".encode_utf16())
        .collect();
    let mut data: FindData = unsafe { std::mem::zeroed() };
    let handle = unsafe { FindFirstFileW(pattern.as_ptr(), &mut data) };
    if handle == INVALID_HANDLE {
        return Err(io::Error::last_os_error());
    }
    let mut found = Vec::new();
    loop {
        let record = Found::from_data(&data);
        if !record.is_dot() {
            found.push(record);
        }
        if unsafe { FindNextFileW(handle, &mut data) } == 0 {
            break;
        }
    }
    unsafe { FindClose(handle) };
    Ok(found)
}
