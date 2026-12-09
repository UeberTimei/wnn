use std::io;
use std::path::Path;
use std::ptr::null_mut;

use crate::check::check;
use crate::handle::{close, open_for_read};
use crate::kernel32::ReadFile;
use crate::layouts::Handle;

pub fn read_prefix(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let handle = open_for_read(path)?;
    let outcome = read_up_to(handle, limit);
    close(handle);
    outcome
}

fn read_up_to(handle: Handle, limit: usize) -> io::Result<Vec<u8>> {
    let mut bytes = vec![0u8; limit];
    let mut read = 0;
    check(unsafe {
        ReadFile(
            handle,
            bytes.as_mut_ptr(),
            limit as u32,
            &mut read,
            null_mut(),
        )
    })?;
    bytes.truncate(read as usize);
    Ok(bytes)
}
