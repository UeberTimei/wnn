use std::slice::from_raw_parts;

use crate::kernel32::{GlobalLock, GlobalUnlock};
use crate::user32::{CloseClipboard, GetClipboardData, OpenClipboard};

const UNICODE_TEXT: u32 = 13;

/// An empty or non-text clipboard yields an empty string.
pub fn clipboard_text() -> String {
    if unsafe { OpenClipboard(0) } == 0 {
        return String::new();
    }
    let memory = unsafe { GetClipboardData(UNICODE_TEXT) };
    let text = unsafe { GlobalLock(memory) }.cast::<u16>();
    let mut length = 0;
    while !text.is_null() && unsafe { *text.add(length) } != 0 {
        length += 1;
    }
    let units = if text.is_null() {
        &[]
    } else {
        unsafe { from_raw_parts(text, length) }
    };
    let copy = String::from_utf16_lossy(units);
    unsafe {
        GlobalUnlock(memory);
        CloseClipboard();
    }
    copy
}
