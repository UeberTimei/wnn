use std::io;
use std::path::Path;
use std::ptr::null;

use crate::shell32::{SHFileOperationW, ShFileOp};
use crate::wide::wide;

const FO_DELETE: u32 = 3;
const SILENT_UNDOABLE: u16 = 0x4 | 0x10 | 0x40 | 0x400;

/// Sends `path` to the Recycle Bin without any dialog.
pub fn trash(path: &Path) -> io::Result<()> {
    let mut from = wide(path);
    from.push(0);
    let mut operation = ShFileOp {
        window: 0,
        function: FO_DELETE,
        from: from.as_ptr(),
        to: null(),
        flags: SILENT_UNDOABLE,
        aborted: 0,
        mappings: 0,
        title: null(),
    };
    match unsafe { SHFileOperationW(&mut operation) } {
        0 if operation.aborted == 0 => Ok(()),
        _ => Err(io::Error::from(io::ErrorKind::Other)),
    }
}
