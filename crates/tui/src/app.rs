use std::io;
use std::time::Duration;

use ratatui::crossterm::event::{self, Event, KeyEvent, KeyEventKind};
use ratatui::DefaultTerminal;
use wnn_session::{Exit, Session};

use crate::effects::perform;
use crate::keymap::translate;
use crate::view;

pub fn run(mut session: Session) -> io::Result<Exit> {
    let mut terminal = ratatui::init();
    let outcome = event_loop(&mut terminal, &mut session);
    ratatui::restore();
    outcome
}

fn event_loop(terminal: &mut DefaultTerminal, session: &mut Session) -> io::Result<Exit> {
    loop {
        session.set_viewport(view::list_height(terminal.size()?.height));
        terminal.draw(|frame| view::render(frame, session))?;
        drain_events(terminal, session)?;
        if let Some(exit) = session.exit() {
            return Ok(exit.clone());
        }
    }
}

fn drain_events(terminal: &mut DefaultTerminal, session: &mut Session) -> io::Result<()> {
    loop {
        if let Event::Key(key) = event::read()? {
            handle_key(terminal, session, key);
        }
        if session.exit().is_some() || !event::poll(Duration::ZERO)? {
            return Ok(());
        }
    }
}

fn handle_key(terminal: &mut DefaultTerminal, session: &mut Session, key: KeyEvent) {
    if key.kind != KeyEventKind::Press {
        return;
    }
    if let Some(action) = translate(session.mode(), key) {
        session.apply(action);
    }
    if let Some(effect) = session.take_effect() {
        perform(terminal, session, effect);
    }
}
