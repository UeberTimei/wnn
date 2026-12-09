mod browse;
mod chord;
mod text;

use wnn_session::{Action, Mode};

use crate::term::KeyEvent;

pub fn translate(mode: Mode, key: KeyEvent) -> Option<Action> {
    if chord::is_interrupt(key) {
        return Some(Action::Quit);
    }
    match mode {
        Mode::Browse => browse::translate(key),
        Mode::Filter | Mode::Jump => text::translate(key, true),
        Mode::Prompt(_) => text::translate(key, false),
        Mode::ConfirmDelete | Mode::Bookmark(_) => text::single_key(key),
        #[cfg(feature = "plugins")]
        Mode::Plugin => text::single_key(key),
        Mode::Help => Some(Action::Cancel),
        Mode::Preview => browse::translate(key),
    }
}
