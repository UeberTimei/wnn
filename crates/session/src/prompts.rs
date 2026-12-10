use wnn_fileops::{copy_as, move_as};

use crate::action::Action;
use crate::mode::{BookmarkIntent, Mode, PromptKind};
use crate::session::Session;

impl Session {
    pub(crate) fn start_filter(&mut self) {
        let current = self.context().filter().to_string();
        self.input.set(current);
        self.mode = Mode::Filter;
    }

    pub(crate) fn start_new(&mut self) {
        self.input.clear();
        self.mode = Mode::Prompt(PromptKind::New);
    }

    pub(crate) fn start_named(&mut self, kind: PromptKind) {
        let Some(name) = self.context().current().map(|entry| entry.name.clone()) else {
            return;
        };
        self.input.set(name);
        self.mode = Mode::Prompt(kind);
    }

    pub(crate) fn start_open_with(&mut self) {
        if self.current_file().is_none() {
            return self.notify("not a file");
        }
        self.input.clear();
        self.mode = Mode::Prompt(PromptKind::OpenWith);
    }

    pub(crate) fn start_delete(&mut self) {
        let targets = self.targets();
        if targets.is_empty() {
            return;
        }
        self.pending_delete = targets;
        self.mode = Mode::ConfirmDelete;
    }

    pub(crate) fn filtering(&mut self, action: Action) {
        match action {
            Action::Char('/') => self.context_mut().cycle_filter_mode(),
            Action::Up => self.context_mut().move_by(-1),
            Action::Down => self.context_mut().move_by(1),
            Action::Submit if self.type_to_nav => self.open_selected(),
            Action::Submit => self.mode = Mode::Browse,
            Action::Cancel => {
                self.input.clear();
                self.sync_filter();
                self.mode = Mode::Browse;
            }
            Action::Backspace if self.type_to_nav && self.input.text().is_empty() => self.go_up(),
            _ => {
                if self.input.edit(action) {
                    self.sync_filter();
                    self.enter_sole_directory();
                }
            }
        }
    }

    pub(crate) fn prompting(&mut self, kind: PromptKind, action: Action) {
        match action {
            Action::Submit => {
                let text = self.input.take();
                self.mode = Mode::Browse;
                self.submit(kind, text);
            }
            Action::Cancel => {
                self.input.clear();
                self.mode = Mode::Browse;
            }
            _ => {
                self.input.edit(action);
            }
        }
    }

    pub(crate) fn confirming_delete(&mut self, action: Action) {
        self.mode = Mode::Browse;
        match action {
            Action::Char('y' | 'Y') => self.delete_pending(),
            _ => self.pending_delete.clear(),
        }
    }

    pub(crate) fn bookmarking(&mut self, intent: BookmarkIntent, action: Action) {
        self.mode = Mode::Browse;
        let Action::Char(key) = action else {
            return;
        };
        match intent {
            BookmarkIntent::Jump => match self.bookmarks.resolve(key) {
                Some(target) => self.enter(target),
                None => self.notify(["no bookmark '", key.encode_utf8(&mut [0; 4]), "'"].concat()),
            },
            BookmarkIntent::Set => {
                let here = self.context().cwd().to_path_buf();
                if self.bookmarks.set(key, here) {
                    self.save_state();
                    self.notify(["bookmark ", key.encode_utf8(&mut [0; 4]), " saved"].concat());
                } else {
                    self.notify("bookmark keys: 0-9");
                }
            }
        }
    }

    fn submit(&mut self, kind: PromptKind, text: String) {
        match kind {
            PromptKind::Rename => self.place_current_as(&text, move_as),
            PromptKind::New => self.create_entry(&text),
            PromptKind::OpenWith => self.open_with(text),
            PromptKind::Remote => self.connect_remote(&text),
            PromptKind::CopyAs => self.place_current_as(&text, copy_as),
            PromptKind::MoveAs => self.place_current_as(&text, move_as),
        }
    }

    fn sync_filter(&mut self) {
        let text = self.input.text();
        self.context_mut().set_filter(&text);
    }
}
