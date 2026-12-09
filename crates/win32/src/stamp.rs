use std::path::Path;
use std::ptr::null_mut;

use crate::handle::{close, open_directory};
use crate::kernel32::GetFileTime;

/// The last-write time of the directory itself, which moves whenever an entry is added, removed or renamed.
/// It is read through an open handle because the copy cached in the parent's index can lag behind.
pub fn modified_stamp(path: &Path) -> Option<u64> {
    let handle = open_directory(path).ok()?;
    let mut written = 0u64;
    let ok = unsafe { GetFileTime(handle, null_mut(), null_mut(), &mut written) };
    close(handle);
    (ok != 0).then_some(written)
}
