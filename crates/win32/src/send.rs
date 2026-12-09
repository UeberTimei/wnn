use std::io;
use std::path::Path;

use crate::handle::{close, open_for_write, write_all, OPEN_EXISTING, SHARE_READ};

/// Writes to a file or pipe that already exists, without creating or truncating it.
pub fn send_to_existing(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let handle = open_for_write(path, SHARE_READ, OPEN_EXISTING)?;
    let outcome = write_all(handle, bytes);
    close(handle);
    outcome
}
