use std::sync::atomic::Ordering;

use crate::console::{handle, mode, Stream, CONSOLE_INPUT};
use crate::handle::{open_console_input, read_all};

/// When input is piped, drains it and rebinds standard input to the console so keys still work.
pub fn take_piped_stdin() -> Option<Vec<u8>> {
    mode(Stream::Input).err()?;
    let piped = read_all(handle(Stream::Input), usize::MAX).ok()?;
    CONSOLE_INPUT.store(open_console_input().ok()?, Ordering::Relaxed);
    Some(piped)
}
