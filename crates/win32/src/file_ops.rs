use std::io;
use std::path::Path;
use std::ptr::null;

use crate::attributes::exists;
use crate::check::check;
use crate::handle::{
    close, open_for_read, open_for_write, read_all, write_all, CREATE_ALWAYS, CREATE_NEW,
    SHARE_NONE, SHARE_READ,
};
use crate::kernel32::{CopyFileW, CreateDirectoryW, DeleteFileW, MoveFileExW, RemoveDirectoryW};
use crate::wide::wide;

const REPLACE_EXISTING: u32 = 1;

pub fn copy_file(source: &Path, target: &Path) -> io::Result<()> {
    check(unsafe { CopyFileW(wide(source).as_ptr(), wide(target).as_ptr(), 0) })
}

pub fn move_path(source: &Path, target: &Path) -> io::Result<()> {
    check(unsafe {
        MoveFileExW(
            wide(source).as_ptr(),
            wide(target).as_ptr(),
            REPLACE_EXISTING,
        )
    })
}

pub fn create_dir(path: &Path) -> io::Result<()> {
    check(unsafe { CreateDirectoryW(wide(path).as_ptr(), null()) })
}

pub fn create_dir_all(path: &Path) -> io::Result<()> {
    if exists(path) {
        return Ok(());
    }
    if let Some(parent) = enclosing_directory(path) {
        create_dir_all(parent)?;
    }
    create_dir(path)
}

fn enclosing_directory(path: &Path) -> Option<&Path> {
    let std::borrow::Cow::Borrowed(text) = path.to_string_lossy() else {
        return None;
    };
    let text = text.trim_end_matches(['\\', '/']);
    let parent = &text[..text.rfind(['\\', '/'])?];
    (!parent.is_empty()).then(|| Path::new(parent))
}

pub fn create_new_file(path: &Path) -> io::Result<()> {
    close(open_for_write(path, SHARE_NONE, CREATE_NEW)?);
    Ok(())
}

/// Replaces the contents of `path` with `bytes`, creating the file when needed.
pub fn write_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let handle = open_for_write(path, SHARE_READ, CREATE_ALWAYS)?;
    let outcome = write_all(handle, bytes);
    close(handle);
    outcome
}

pub fn read_file(path: &Path) -> io::Result<Vec<u8>> {
    let handle = open_for_read(path)?;
    let outcome = read_all(handle, usize::MAX);
    close(handle);
    outcome
}

pub fn remove_file(path: &Path) -> io::Result<()> {
    check(unsafe { DeleteFileW(wide(path).as_ptr()) })
}

pub fn remove_dir(path: &Path) -> io::Result<()> {
    check(unsafe { RemoveDirectoryW(wide(path).as_ptr()) })
}
