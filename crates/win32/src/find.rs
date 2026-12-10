use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use crate::kernel32::{FindClose, FindFirstFileW, FindNextFileW};
use crate::layouts::{FindData, Handle};
use crate::wide::wide;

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

/// Reads a directory one record at a time, so a huge directory can be read in slices.
pub struct DirReader {
    handle: Handle,
    data: FindData,
    unread: bool,
}

impl DirReader {
    pub fn open(dir: &Path) -> io::Result<Self> {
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
        Ok(Self {
            handle,
            data,
            unread: true,
        })
    }

    fn close(&mut self) {
        unsafe { FindClose(self.handle) };
        self.handle = INVALID_HANDLE;
    }
}

impl Iterator for DirReader {
    type Item = Found;

    fn next(&mut self) -> Option<Found> {
        loop {
            if self.handle == INVALID_HANDLE {
                return None;
            }
            let fresh = std::mem::take(&mut self.unread);
            if !fresh && unsafe { FindNextFileW(self.handle, &mut self.data) } == 0 {
                self.close();
                return None;
            }
            let record = Found::from_data(&self.data);
            if !record.is_dot() {
                return Some(record);
            }
        }
    }
}

impl Drop for DirReader {
    fn drop(&mut self) {
        if self.handle != INVALID_HANDLE {
            self.close();
        }
    }
}

pub fn find_all(dir: &Path) -> io::Result<Vec<Found>> {
    Ok(DirReader::open(dir)?.collect())
}

pub fn find_one(path: &Path) -> io::Result<Found> {
    let mut data: FindData = unsafe { std::mem::zeroed() };
    let handle = unsafe { FindFirstFileW(wide(path).as_ptr(), &mut data) };
    if handle == INVALID_HANDLE {
        return Err(io::Error::last_os_error());
    }
    unsafe { FindClose(handle) };
    Ok(Found::from_data(&data))
}
