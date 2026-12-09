use std::ffi::OsString;
use std::path::PathBuf;
use std::ptr::copy_nonoverlapping;

use crate::kernel32::{GlobalAlloc, GlobalLock, GlobalUnlock};
use crate::user32::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
use crate::wide::wide;

const UNICODE_TEXT: u32 = 13;
const MOVEABLE: u32 = 2;

/// Best effort: a busy or unavailable clipboard must never interrupt browsing.
pub fn set_clipboard_paths(paths: &[PathBuf]) {
    let mut text = OsString::new();
    for path in paths {
        text.push(path);
        text.push("\r\n");
    }
    let units = wide(text);
    let memory = unsafe { GlobalAlloc(MOVEABLE, units.len() * 2) };
    let target = unsafe { GlobalLock(memory) }.cast::<u16>();
    if target.is_null() || unsafe { OpenClipboard(0) } == 0 {
        return;
    }
    unsafe {
        copy_nonoverlapping(units.as_ptr(), target, units.len());
        GlobalUnlock(memory);
        EmptyClipboard();
        SetClipboardData(UNICODE_TEXT, memory);
        CloseClipboard();
    }
}
