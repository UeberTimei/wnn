use wnn_session::Session;

use crate::effects::foreground;

pub fn show_output(session: &mut Session) {
    if let Ok(program) = std::env::var("NNN_HELP") {
        let cwd = session.context().cwd().to_path_buf();
        let _ = foreground(&["cmd /d /c ", &program, " & pause"].concat(), None, &cwd);
    }
}
