use std::ptr::null;

use crate::kernel32::LCMapStringEx;

const LCMAP_LOWERCASE: u32 = 0x100;

/// Lowercases UTF-16 text with the OS tables, so the binary carries no Unicode case data.
pub fn lower_utf16(text: &[u16]) -> Vec<u16> {
    let mut lowered = vec![0u16; text.len()];
    let written = unsafe {
        LCMapStringEx(
            null(),
            LCMAP_LOWERCASE,
            text.as_ptr(),
            text.len() as i32,
            lowered.as_mut_ptr(),
            lowered.len() as i32,
            null(),
            null(),
            0,
        )
    };
    lowered.truncate(usize::try_from(written).unwrap_or(0));
    lowered
}
