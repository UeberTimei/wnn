use std::io;
use std::ptr::null_mut;

use crate::check::check;
use crate::console::{handle, mode, Stream};
use crate::handle::write_all;
use crate::kernel32::WriteConsoleW;
use crate::layouts::Handle;

const CONSOLE_CHUNK: usize = 8192;
const HIGH_SURROGATES: std::ops::Range<u16> = 0xD800..0xDC00;

/// Writes to the console as UTF-16, or as raw UTF-8 bytes when the stream is redirected.
pub fn write(stream: Stream, text: &str) -> io::Result<()> {
    let target = handle(stream);
    if mode(stream).is_ok() {
        write_console(target, &text.encode_utf16().collect::<Vec<_>>())
    } else {
        write_all(target, text.as_bytes())
    }
}

fn write_console(target: Handle, mut wide: &[u16]) -> io::Result<()> {
    while !wide.is_empty() {
        let chunk = next_chunk(wide);
        let mut written = 0;
        let result = unsafe {
            WriteConsoleW(
                target,
                chunk.as_ptr(),
                chunk.len() as u32,
                &mut written,
                null_mut(),
            )
        };
        check(result)?;
        wide = &wide[written as usize..];
    }
    Ok(())
}

fn next_chunk(wide: &[u16]) -> &[u16] {
    let end = wide.len().min(CONSOLE_CHUNK);
    let splits_pair = end < wide.len() && HIGH_SURROGATES.contains(&wide[end - 1]);
    &wide[..end - usize::from(splits_pair)]
}
