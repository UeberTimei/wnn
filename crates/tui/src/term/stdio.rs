use std::io;

use wnn_win32::{write, Stream};

pub fn print_line(text: &str) -> io::Result<()> {
    write_line(Stream::Output, text)
}

pub fn eprint_line(text: &str) -> io::Result<()> {
    write_line(Stream::Error, text)
}

fn write_line(stream: Stream, text: &str) -> io::Result<()> {
    write(stream, text)?;
    write(stream, "\n")
}
