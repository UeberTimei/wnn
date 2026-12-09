use std::io;
use std::path::PathBuf;

use wnn_entries::{read_paths, OrderTable, UsageScan};
use wnn_text::describe_io;

use crate::bookmarks::Bookmarks;
use crate::context::Context;
use crate::effects::{Effect, Exit};
use crate::input::Input;
use crate::mode::Mode;
use crate::selection::Selection;

pub const CONTEXT_COUNT: usize = 4;
const DEFAULT_VIEWPORT: usize = 20;

#[derive(Debug)]
pub struct Session {
    pub(crate) contexts: Vec<Context>,
    pub(crate) active: usize,
    pub(crate) start_dir: PathBuf,
    pub(crate) selection: Selection,
    pub(crate) bookmarks: Bookmarks,
    pub(crate) state_file: Option<PathBuf>,
    pub(crate) mode: Mode,
    pub(crate) input: Input,
    pub(crate) type_to_nav: bool,
    pub(crate) auto_next: bool,
    pub(crate) pending_delete: Vec<PathBuf>,
    pub(crate) status: Option<String>,
    pub(crate) effect: Option<Effect>,
    pub(crate) exit: Option<Exit>,
    pub(crate) viewport: usize,
    pub(crate) edit_text: bool,
    pub(crate) hovered: Option<PathBuf>,
    pub(crate) picker: bool,
    pub(crate) scans: Vec<Option<UsageScan>>,
}

impl Session {
    pub fn new(start: PathBuf) -> io::Result<Self> {
        Self::with_orders(start, OrderTable::from_env())
    }

    pub fn with_orders(start: PathBuf, orders: OrderTable) -> io::Result<Self> {
        let first = Context::open(start.clone(), orders)?;
        Ok(Self {
            contexts: vec![first; CONTEXT_COUNT],
            active: 0,
            start_dir: start,
            selection: Selection::default(),
            bookmarks: Bookmarks::default(),
            state_file: None,
            mode: Mode::Browse,
            input: Input::default(),
            type_to_nav: false,
            auto_next: false,
            pending_delete: Vec::new(),
            status: None,
            effect: None,
            exit: None,
            viewport: DEFAULT_VIEWPORT,
            edit_text: false,
            hovered: None,
            picker: false,
            scans: (0..CONTEXT_COUNT).map(|_| None).collect(),
        })
    }

    pub fn list(&mut self, paths: &str) {
        let entries = read_paths(paths);
        for context in &mut self.contexts {
            context.listed = Some(entries.clone());
            let _ = context.reload();
        }
    }

    pub fn context(&self) -> &Context {
        &self.contexts[self.active]
    }

    pub fn contexts(&self) -> &[Context] {
        &self.contexts
    }

    pub fn active_index(&self) -> usize {
        self.active
    }

    pub fn selection(&self) -> &Selection {
        &self.selection
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn input(&self) -> &Input {
        &self.input
    }

    pub fn type_to_nav(&self) -> bool {
        self.type_to_nav
    }

    pub fn auto_next(&self) -> bool {
        self.auto_next
    }

    pub fn status(&self) -> Option<&str> {
        self.status.as_deref()
    }

    pub fn pending_delete_count(&self) -> usize {
        self.pending_delete.len()
    }

    pub fn exit(&self) -> Option<&Exit> {
        self.exit.as_ref()
    }

    pub fn take_effect(&mut self) -> Option<Effect> {
        self.effect.take()
    }

    /// Opening a file reports it as the pick and exits instead of launching it.
    pub fn enable_picker(&mut self) {
        self.picker = true;
    }

    pub fn notify(&mut self, message: impl Into<String>) {
        self.status = Some(message.into());
    }

    /// Opening a text file starts the editor instead of the default application.
    pub fn edit_text_files(&mut self, enabled: bool) {
        self.edit_text = enabled;
    }

    pub fn set_viewport(&mut self, height: usize) {
        self.viewport = height;
        self.context_mut().fit_viewport(height);
    }

    pub(crate) fn context_mut(&mut self) -> &mut Context {
        &mut self.contexts[self.active]
    }

    pub(crate) fn report(&mut self, result: io::Result<()>) {
        if let Err(error) = result {
            self.notify(describe_io(&error));
        }
    }
}
