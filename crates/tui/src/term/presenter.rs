use std::io;

use super::flush;
use super::frame::Frame;
use super::screen::{session_count, write};

/// Paints frames, sending only what changed since the previous one.
#[derive(Default)]
pub struct Presenter {
    painted: Option<(Frame, u32)>,
}

impl Presenter {
    pub fn present(&mut self, frame: Frame) -> io::Result<()> {
        let sessions = session_count();
        let previous = self
            .painted
            .as_ref()
            .filter(|(_, session)| *session == sessions)
            .map(|(old, _)| old);
        write(&flush::encode(&frame, previous))?;
        self.painted = Some((frame, sessions));
        Ok(())
    }
}
