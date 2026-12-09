use wnn_session::Action;

use super::chord::is_control;
use crate::term::{KeyCode, KeyEvent};

pub fn translate(key: KeyEvent, navigable: bool) -> Option<Action> {
    match key.code {
        KeyCode::Char('n') if navigable && is_control(key) => Some(Action::ToggleTypeToNav),
        KeyCode::Char(symbol) if !is_control(key) => Some(Action::Char(symbol)),
        KeyCode::Backspace => Some(Action::Backspace),
        KeyCode::Left => Some(Action::CursorLeft),
        KeyCode::Right => Some(Action::CursorRight),
        KeyCode::Enter => Some(Action::Submit),
        KeyCode::Esc => Some(Action::Cancel),
        KeyCode::Up if navigable => Some(Action::Up),
        KeyCode::Down if navigable => Some(Action::Down),
        _ => None,
    }
}

/// Modes that wait for one key: any key that is not a character cancels.
pub fn single_key(key: KeyEvent) -> Option<Action> {
    match key.code {
        KeyCode::Char(symbol) => Some(Action::Char(symbol)),
        _ => Some(Action::Cancel),
    }
}
