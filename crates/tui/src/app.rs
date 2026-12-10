use std::io;

use wnn_session::{Action, Exit, Session};

use crate::effects::perform;
use crate::help_program::show_output;
use crate::hover::publish;
use crate::idle::lock_when_idle;
use crate::keymap::translate;
use crate::palette::Palette;
use crate::stats::stats_line;
use crate::term::{self, Frame, Input, KeyEvent, Presenter};
use crate::view;

pub fn run(mut session: Session) -> io::Result<Exit> {
    term::resume()?;
    let outcome = event_loop(&mut session);
    term::suspend();
    outcome
}

fn event_loop(session: &mut Session) -> io::Result<Exit> {
    let mut input = Input::default();
    let palette = Palette::from_env();
    let mut presenter = Presenter::default();
    loop {
        session.poll_usage();
        let (width, height) = term::size()?;
        session.set_viewport(view::list_height(height));
        let mut frame = Frame::new(width, height);
        view::render(&mut frame, session, &palette);
        presenter.present(frame)?;
        drain_events(&mut input, session)?;
        if let Some(exit) = session.exit() {
            return Ok(exit.clone());
        }
    }
}

/// Handles the key that woke the loop and every key already queued, so a burst costs one redraw.
fn drain_events(input: &mut Input, session: &mut Session) -> io::Result<()> {
    lock_when_idle();
    let mut block = !session.is_scanning();
    while let Some(key) = input.next_key(block)? {
        handle_key(session, key);
        if session.exit().is_some() {
            break;
        }
        block = false;
    }
    Ok(())
}

fn show_stats(session: &mut Session) {
    if let Some(line) = session.context().current().map(stats_line) {
        session.notify(line);
    }
}

fn handle_key(session: &mut Session, key: KeyEvent) {
    match translate(session.mode(), key) {
        Some(Action::Stats) => show_stats(session),
        Some(Action::Help) => {
            show_output(session);
            session.apply(Action::Help);
        }
        Some(action) => session.apply(action),
        None => {}
    }
    while let Some(effect) = session.take_effect() {
        perform(session, effect);
    }
    publish(session);
}
