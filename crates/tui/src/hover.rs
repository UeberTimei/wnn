use std::env;
use std::path::Path;

use wnn_session::Session;
use wnn_win32::send_to_existing;

const PIPE_VARIABLE: &str = "NNN_FIFO";

pub fn publish(session: &mut Session) {
    let Some(path) = session.take_hover() else {
        return;
    };
    if let Some(pipe) = env::var_os(PIPE_VARIABLE) {
        let line = [path.to_string_lossy().as_ref(), "\n"].concat();
        let _ = send_to_existing(Path::new(&pipe), line.as_bytes());
    }
}
