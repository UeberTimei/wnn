use std::io;
use std::sync::atomic::{AtomicIsize, Ordering};

use crate::check::check;
use crate::kernel32::{
    GetConsoleMode, GetConsoleScreenBufferInfo, GetNumberOfConsoleInputEvents, GetStdHandle,
    ReadConsoleInputW, SetConsoleMode, WaitForSingleObject,
};
use crate::layouts::{Handle, InputRecord, KeyRecord, ScreenInfo};

const INPUT_HANDLE: u32 = 0xFFFF_FFF6;
pub(crate) static CONSOLE_INPUT: AtomicIsize = AtomicIsize::new(0);
const OUTPUT_HANDLE: u32 = 0xFFFF_FFF5;
const ERROR_HANDLE: u32 = 0xFFFF_FFF4;
const KEY_EVENT: u16 = 1;

#[derive(Clone, Copy)]
pub enum Stream {
    Input,
    Output,
    Error,
}

pub(crate) fn handle(stream: Stream) -> Handle {
    let id = match stream {
        Stream::Input => match CONSOLE_INPUT.load(Ordering::Relaxed) {
            0 => INPUT_HANDLE,
            console => return console,
        },
        Stream::Output => OUTPUT_HANDLE,
        Stream::Error => ERROR_HANDLE,
    };
    unsafe { GetStdHandle(id) }
}

pub fn mode(stream: Stream) -> io::Result<u32> {
    let mut mode = 0;
    check(unsafe { GetConsoleMode(handle(stream), &mut mode) })?;
    Ok(mode)
}

pub fn set_mode(stream: Stream, mode: u32) -> io::Result<()> {
    check(unsafe { SetConsoleMode(handle(stream), mode) })
}

pub fn pending_inputs() -> io::Result<u32> {
    let mut count = 0;
    check(unsafe { GetNumberOfConsoleInputEvents(handle(Stream::Input), &mut count) })?;
    Ok(count)
}

/// Reads one console event; yields it only when it is a key press.
pub fn read_key_press() -> io::Result<Option<KeyRecord>> {
    let mut record = InputRecord::default();
    let mut read = 0;
    check(unsafe { ReadConsoleInputW(handle(Stream::Input), &mut record, 1, &mut read) })?;
    let is_press = read == 1 && record.event_type == KEY_EVENT && record.key.key_down != 0;
    Ok(is_press.then_some(record.key))
}

pub fn wait_input(milliseconds: u32) -> bool {
    unsafe { WaitForSingleObject(handle(Stream::Input), milliseconds) == 0 }
}

pub fn window_size() -> io::Result<(usize, usize)> {
    let mut info = ScreenInfo::default();
    check(unsafe { GetConsoleScreenBufferInfo(handle(Stream::Output), &mut info) })?;
    let [left, top, right, bottom] = info.window;
    let span = |start: i16, end: i16| usize::try_from(end - start + 1).unwrap_or(0);
    Ok((span(left, right), span(top, bottom)))
}
