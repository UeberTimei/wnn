mod browse;
mod chord;
mod text;

use ratatui::crossterm::event::KeyEvent;
use wnn_session::{Action, Mode};

pub fn translate(mode: Mode, key: KeyEvent) -> Option<Action> {
    if chord::is_interrupt(key) {
        return Some(Action::Quit);
    }
    match mode {
        Mode::Browse => browse::translate(key),
        Mode::Filter => text::translate(key, true),
        Mode::Prompt(_) => text::translate(key, false),
        Mode::ConfirmDelete | Mode::Bookmark(_) => text::single_key(key),
        Mode::Help => Some(Action::Cancel),
    }
}
