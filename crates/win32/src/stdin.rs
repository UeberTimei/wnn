use crate::console::{handle, mode, Stream, INPUT_HANDLE};
use crate::handle::{open_console_input, read_all};
use crate::kernel32::SetStdHandle;

/// When input is piped, drains it and rebinds standard input to the console so keys still work.
pub fn take_piped_stdin() -> Option<Vec<u8>> {
    mode(Stream::Input).err()?;
    let piped = read_all(handle(Stream::Input)).ok()?;
    unsafe { SetStdHandle(INPUT_HANDLE, open_console_input().ok()?) };
    Some(piped)
}
