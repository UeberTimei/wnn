use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Ctrl without Alt; Windows reports AltGr characters as Ctrl+Alt, which are plain typing.
pub fn is_control(key: KeyEvent) -> bool {
    key.modifiers.contains(KeyModifiers::CONTROL) && !key.modifiers.contains(KeyModifiers::ALT)
}

pub fn is_interrupt(key: KeyEvent) -> bool {
    is_control(key) && key.code == KeyCode::Char('c')
}
