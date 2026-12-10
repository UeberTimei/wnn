use std::io;
use std::path::Path;

use crate::handle::{close, open_for_read, read_all};

pub fn read_prefix(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let handle = open_for_read(path)?;
    let outcome = read_all(handle, limit);
    close(handle);
    outcome.map(|mut bytes| {
        bytes.truncate(limit);
        bytes
    })
}
