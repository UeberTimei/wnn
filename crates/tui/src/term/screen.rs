use std::io;
use std::sync::atomic::{AtomicU32, Ordering};

use wnn_win32::{mode, set_mode, window_size, write as write_stream, Stream};

use super::flush;
use super::frame::Frame;

const RAW_INPUT: u32 = 0x80;
const VT_OUTPUT: u32 = 0x1 | 0x4;
const ENTER: &str = "\x1b[?1049h\x1b[?25l";
const LEAVE: &str = "\x1b[0m\x1b[?25h\x1b[?1049l";

static SAVED_INPUT: AtomicU32 = AtomicU32::new(0);
static SAVED_OUTPUT: AtomicU32 = AtomicU32::new(0);

pub fn resume() -> io::Result<()> {
    let input = mode(Stream::Input)?;
    let output = mode(Stream::Output)?;
    SAVED_INPUT.store(input, Ordering::Relaxed);
    SAVED_OUTPUT.store(output, Ordering::Relaxed);
    set_mode(Stream::Input, RAW_INPUT)?;
    set_mode(Stream::Output, output | VT_OUTPUT)?;
    write(ENTER)
}

pub fn suspend() {
    let _ = write(LEAVE);
    let _ = set_mode(Stream::Input, SAVED_INPUT.load(Ordering::Relaxed));
    let _ = set_mode(Stream::Output, SAVED_OUTPUT.load(Ordering::Relaxed));
}

pub fn size() -> io::Result<(usize, usize)> {
    window_size()
}

pub fn present(frame: &Frame) -> io::Result<()> {
    write(&flush::encode(frame))
}

fn write(text: &str) -> io::Result<()> {
    write_stream(Stream::Output, text)
}
