use std::io;

use wnn_win32::{pending_inputs, read_key_press, KeyRecord};

use super::key::{KeyCode, KeyEvent, KeyModifiers};

const RIGHT_ALT: u32 = 0x1;
const LEFT_ALT: u32 = 0x2;
const RIGHT_CTRL: u32 = 0x4;
const LEFT_CTRL: u32 = 0x8;

/// Turns console key records into key events, joining UTF-16 surrogate pairs.
#[derive(Default)]
pub struct Input {
    high_surrogate: Option<u16>,
}

impl Input {
    /// Returns the next key press, or `None` when `block` is false and nothing is pending.
    pub fn next_key(&mut self, block: bool) -> io::Result<Option<KeyEvent>> {
        loop {
            if !block && pending_inputs()? == 0 {
                return Ok(None);
            }
            if let Some(key) = read_key_press()?.and_then(|record| self.decode(record)) {
                return Ok(Some(key));
            }
        }
    }

    fn decode(&mut self, record: KeyRecord) -> Option<KeyEvent> {
        let modifiers = modifiers_of(record.control_state);
        let code = special(record.virtual_key)
            .or_else(|| control_letter(record.virtual_key, modifiers))
            .or_else(|| self.character(record.unicode))?;
        Some(KeyEvent::new(code, modifiers))
    }

    fn character(&mut self, unit: u16) -> Option<KeyCode> {
        match unit {
            0 => None,
            0xD800..=0xDBFF => {
                self.high_surrogate = Some(unit);
                None
            }
            _ => {
                let units = self.high_surrogate.take().into_iter().chain([unit]);
                char::decode_utf16(units).next()?.ok().map(KeyCode::Char)
            }
        }
    }
}

fn modifiers_of(state: u32) -> KeyModifiers {
    let control = (state & (LEFT_CTRL | RIGHT_CTRL) != 0).then_some(KeyModifiers::CONTROL);
    let alt = (state & (LEFT_ALT | RIGHT_ALT) != 0).then_some(KeyModifiers::ALT);
    [control, alt]
        .into_iter()
        .flatten()
        .fold(KeyModifiers::NONE, KeyModifiers::union)
}

fn special(virtual_key: u16) -> Option<KeyCode> {
    match virtual_key {
        0x08 => Some(KeyCode::Backspace),
        0x09 => Some(KeyCode::Tab),
        0x0D => Some(KeyCode::Enter),
        0x1B => Some(KeyCode::Esc),
        0x21 => Some(KeyCode::PageUp),
        0x22 => Some(KeyCode::PageDown),
        0x23 => Some(KeyCode::End),
        0x24 => Some(KeyCode::Home),
        0x25 => Some(KeyCode::Left),
        0x26 => Some(KeyCode::Up),
        0x27 => Some(KeyCode::Right),
        0x28 => Some(KeyCode::Down),
        function @ 0x70..=0x7B => Some(KeyCode::F((function - 0x6F) as u8)),
        _ => None,
    }
}

/// Ctrl+letter arrives as a control character; the virtual key names the letter.
/// AltGr (Ctrl+Alt) is ordinary typing and is left to the character path.
fn control_letter(virtual_key: u16, modifiers: KeyModifiers) -> Option<KeyCode> {
    let is_control =
        modifiers.contains(KeyModifiers::CONTROL) && !modifiers.contains(KeyModifiers::ALT);
    let is_letter = (0x41..=0x5A).contains(&virtual_key);
    (is_control && is_letter).then(|| KeyCode::Char(char::from(virtual_key as u8 + 32)))
}
