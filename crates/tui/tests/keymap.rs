use wnn_session::{Action, BookmarkIntent, Mode, PromptKind};
use wnn_tui::{translate, KeyCode, KeyEvent, KeyModifiers};

fn press(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn ctrl(symbol: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(symbol), KeyModifiers::CONTROL)
}

fn browse(symbol: char) -> Option<Action> {
    translate(Mode::Browse, press(KeyCode::Char(symbol)))
}

#[test]
fn vim_and_arrow_keys_navigate() {
    assert_eq!(browse('j'), Some(Action::Down));
    assert_eq!(browse('k'), Some(Action::Up));
    assert_eq!(browse('h'), Some(Action::Parent));
    assert_eq!(browse('l'), Some(Action::Open));
    assert_eq!(
        translate(Mode::Browse, press(KeyCode::Enter)),
        Some(Action::Open)
    );
    assert_eq!(
        translate(Mode::Browse, press(KeyCode::Left)),
        Some(Action::Parent)
    );
}

#[test]
fn digits_one_to_four_switch_contexts() {
    assert_eq!(browse('1'), Some(Action::SwitchContext(0)));
    assert_eq!(browse('4'), Some(Action::SwitchContext(3)));
    assert_eq!(browse('5'), None);
    assert_eq!(
        translate(Mode::Browse, press(KeyCode::Tab)),
        Some(Action::NextContext)
    );
}

#[test]
fn file_commands_follow_nnn() {
    assert_eq!(browse(' '), Some(Action::ToggleSelect));
    assert_eq!(browse('p'), Some(Action::PasteCopy));
    assert_eq!(browse('v'), Some(Action::PasteMove));
    assert_eq!(browse('L'), Some(Action::PasteLink));
    assert_eq!(browse('Y'), Some(Action::StartCopyAs));
    assert_eq!(browse('V'), Some(Action::StartMoveAs));
    assert_eq!(browse('x'), Some(Action::StartDelete));
    assert_eq!(browse('/'), Some(Action::StartFilter));
}

#[test]
fn control_chords_are_distinct_from_plain_letters() {
    assert_eq!(translate(Mode::Browse, ctrl('g')), Some(Action::QuitToCwd));
    assert_eq!(translate(Mode::Browse, ctrl('d')), Some(Action::PageDown));
    assert_eq!(translate(Mode::Browse, ctrl('z')), None);
}

#[test]
fn ctrl_c_quits_from_every_mode() {
    let modes = [
        Mode::Browse,
        Mode::Filter,
        Mode::Prompt(PromptKind::New),
        Mode::ConfirmDelete,
        Mode::Bookmark(BookmarkIntent::Jump),
        Mode::Help,
    ];
    for mode in modes {
        assert_eq!(translate(mode, ctrl('c')), Some(Action::Quit), "{mode:?}");
    }
}

#[test]
fn text_modes_type_letters_instead_of_running_commands() {
    let letter = press(KeyCode::Char('q'));
    assert_eq!(translate(Mode::Filter, letter), Some(Action::Char('q')));
    assert_eq!(
        translate(Mode::Prompt(PromptKind::Rename), letter),
        Some(Action::Char('q'))
    );
    assert_eq!(
        translate(Mode::Filter, press(KeyCode::Enter)),
        Some(Action::Submit)
    );
    assert_eq!(
        translate(Mode::Filter, press(KeyCode::Esc)),
        Some(Action::Cancel)
    );
}

#[test]
fn only_the_filter_lets_arrows_move_the_cursor() {
    assert_eq!(
        translate(Mode::Filter, press(KeyCode::Down)),
        Some(Action::Down)
    );
    assert_eq!(
        translate(Mode::Prompt(PromptKind::New), press(KeyCode::Down)),
        None
    );
}

#[test]
fn single_key_modes_cancel_on_anything_but_a_character() {
    let mode = Mode::ConfirmDelete;
    assert_eq!(
        translate(mode, press(KeyCode::Char('y'))),
        Some(Action::Char('y'))
    );
    assert_eq!(translate(mode, press(KeyCode::Enter)), Some(Action::Cancel));
}

#[test]
fn help_closes_on_any_key() {
    assert_eq!(
        translate(Mode::Help, press(KeyCode::Char('x'))),
        Some(Action::Cancel)
    );
}

#[cfg(feature = "plugins")]
#[test]
fn semicolon_starts_a_plugin_and_the_next_key_picks_it() {
    assert_eq!(browse(';'), Some(Action::StartPlugin));
    assert_eq!(
        translate(Mode::Plugin, press(KeyCode::Char('f'))),
        Some(Action::Char('f'))
    );
    assert_eq!(
        translate(Mode::Plugin, press(KeyCode::Enter)),
        Some(Action::Cancel)
    );
}
