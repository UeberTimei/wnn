use wnn_session::Action;

use super::chord::is_control;
use crate::term::{KeyCode, KeyEvent};

pub fn translate(key: KeyEvent) -> Option<Action> {
    match key.code {
        KeyCode::Char(symbol) if is_control(key) => control(symbol),
        KeyCode::Char(symbol) => plain(symbol),
        other => special(other),
    }
}

fn special(code: KeyCode) -> Option<Action> {
    match code {
        KeyCode::Up => Some(Action::Up),
        KeyCode::Down => Some(Action::Down),
        KeyCode::Left | KeyCode::Backspace => Some(Action::Parent),
        KeyCode::Right | KeyCode::Enter => Some(Action::Open),
        KeyCode::PageUp => Some(Action::PageUp),
        KeyCode::PageDown => Some(Action::PageDown),
        KeyCode::Home => Some(Action::First),
        KeyCode::End => Some(Action::Last),
        KeyCode::Esc => Some(Action::Escape),
        KeyCode::Tab => Some(Action::NextContext),
        KeyCode::F(1) => Some(Action::Help),
        _ => None,
    }
}

fn control(symbol: char) -> Option<Action> {
    match symbol {
        'u' => Some(Action::PageUp),
        'd' => Some(Action::PageDown),
        'r' => Some(Action::Reload),
        'g' => Some(Action::QuitToCwd),
        'n' => Some(Action::ToggleTypeToNav),
        'j' => Some(Action::ToggleAutoNext),
        _ => None,
    }
}

fn plain(symbol: char) -> Option<Action> {
    navigation(symbol)
        .or_else(|| view_setting(symbol))
        .or_else(|| file_command(symbol))
        .or_else(|| session_command(symbol))
}

fn navigation(symbol: char) -> Option<Action> {
    match symbol {
        'k' => Some(Action::Up),
        'j' => Some(Action::Down),
        'h' => Some(Action::Parent),
        'l' => Some(Action::Open),
        'g' => Some(Action::First),
        'G' => Some(Action::Last),
        '~' => Some(Action::Home),
        '-' => Some(Action::Back),
        '@' => Some(Action::GoStart),
        '\\' | '`' => Some(Action::Root),
        'b' => Some(Action::JumpBookmark),
        'B' => Some(Action::SetBookmark),
        '/' => Some(Action::StartFilter),
        'J' => Some(Action::StartJump),
        _ => None,
    }
}

fn view_setting(symbol: char) -> Option<Action> {
    match symbol {
        '.' => Some(Action::ToggleHidden),
        'd' => Some(Action::ToggleDetail),
        'i' => Some(Action::ToggleIcons),
        'P' => Some(Action::TogglePreview),
        't' => Some(Action::CycleSort),
        'T' => Some(Action::ToggleReverse),
        'S' => Some(Action::ToggleUsage),
        'D' => Some(Action::CycleSizeBasis),
        _ => None,
    }
}

fn file_command(symbol: char) -> Option<Action> {
    match symbol {
        ' ' => Some(Action::ToggleSelect),
        'a' => Some(Action::SelectAll),
        'm' => Some(Action::SelectRange),
        'A' => Some(Action::InvertSelection),
        'p' => Some(Action::PasteCopy),
        'v' => Some(Action::PasteMove),
        'L' => Some(Action::PasteLink),
        'C' => Some(Action::Duplicate),
        'Y' => Some(Action::StartCopyAs),
        'V' => Some(Action::StartMoveAs),
        'f' => Some(Action::Stats),
        'x' => Some(Action::StartDelete),
        'r' => Some(Action::StartRename),
        'E' => Some(Action::StartBatchRename),
        'n' => Some(Action::StartNew),
        'o' => Some(Action::StartOpenWith),
        'e' => Some(Action::Edit),
        _ => None,
    }
}

fn session_command(symbol: char) -> Option<Action> {
    match symbol {
        '!' => Some(Action::Shell),
        #[cfg(feature = "plugins")]
        ';' => Some(Action::StartPlugin),
        'c' => Some(Action::StartRemote),
        '?' => Some(Action::Help),
        'R' => Some(Action::Reload),
        'q' => Some(Action::Quit),
        'Q' => Some(Action::QuitToCwd),
        digit @ '1'..='4' => Some(Action::SwitchContext(digit as usize - '1' as usize)),
        _ => None,
    }
}
