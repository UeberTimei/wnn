use std::io;

use wnn_opener::run_foreground;
use wnn_plugins::{plugin_directory, Bindings, Invocation, Launch, Reply, Request};
use wnn_session::Session;
use wnn_text::describe_io;

use crate::term;

pub fn run_plugin(session: &mut Session, key: char) -> Result<(), String> {
    let bindings = Bindings::from_env();
    let plugin = bindings.lookup(key).ok_or_else(|| {
        [
            "no plugin bound to '",
            key.encode_utf8(&mut [0; 4]),
            "' in NNN_PLUG",
        ]
        .concat()
    })?;
    let reply =
        execute(session, plugin).map_err(|error| [plugin, ": ", &describe_io(&error)].concat())?;
    apply(session, reply);
    Ok(())
}

fn execute(session: &Session, plugin: &str) -> io::Result<Reply> {
    let hovered = session.context().current().map(|entry| entry.name.clone());
    let cwd = session.context().cwd().to_path_buf();
    let selection = session.selection().to_vec();
    let invocation = Invocation {
        hovered: hovered.as_deref(),
        cwd: &cwd,
        selection: &selection,
    };
    let launch = Launch::prepare(&plugin_directory(), plugin, invocation)?;
    term::suspend();
    let outcome = run_foreground(launch.command_line(), None, launch.cwd());
    term::resume()?;
    outcome?;
    Ok(launch.finish())
}

fn apply(session: &mut Session, reply: Reply) {
    if reply.clear_selection {
        session.clear_selection();
    }
    if let Some(index) = reply.context {
        session.show_context(index);
    }
    match reply.request {
        Some(Request::ChangeDir(directory)) => session.visit(directory),
        Some(Request::Open(file)) => session.open_path(&file),
        None => {}
    }
}
