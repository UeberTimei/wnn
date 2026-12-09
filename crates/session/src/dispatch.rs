use crate::action::Action;
use crate::effects::{Effect, Exit};
use crate::file_ops::Transfer;
use crate::mode::{BookmarkIntent, Mode, PromptKind};
use crate::session::{Session, CONTEXT_COUNT};

impl Session {
    pub fn apply(&mut self, action: Action) {
        self.dispatch(action);
        if self.exit.is_some() {
            self.save_state();
        }
    }

    fn dispatch(&mut self, action: Action) {
        self.status = None;
        if action == Action::Quit {
            self.exit = Some(Exit::Plain);
            return;
        }
        if action == Action::ToggleTypeToNav {
            return self.toggle_type_to_nav();
        }
        match self.mode {
            Mode::Browse => self.browse(action),
            Mode::Filter => self.filtering(action),
            Mode::Jump => self.jumping(action),
            Mode::Prompt(kind) => self.prompting(kind, action),
            Mode::ConfirmDelete => self.confirming_delete(action),
            Mode::Bookmark(intent) => self.bookmarking(intent, action),
            #[cfg(feature = "plugins")]
            Mode::Plugin => self.choosing_plugin(action),
            Mode::Help => self.mode = Mode::Browse,
            Mode::Preview => self.previewing(action),
        }
        self.resume_type_to_nav();
    }

    pub(crate) fn browse(&mut self, action: Action) {
        match action {
            Action::Up => self.context_mut().move_by(-1),
            Action::Down => self.context_mut().move_by(1),
            Action::PageUp => self.move_page(-1),
            Action::PageDown => self.move_page(1),
            Action::First => self.context_mut().first(),
            Action::Last => self.context_mut().last(),
            Action::Open => self.open_selected(),
            Action::Parent => self.go_up(),
            Action::Home => self.go_home(),
            Action::Back => self.go_back(),
            Action::Root => self.go_root(),
            Action::GoStart => self.enter(self.start_dir.clone()),
            Action::ToggleAutoNext => self.auto_next = !self.auto_next,
            Action::ToggleHidden => self.context_mut().toggle_hidden(),
            Action::ToggleDetail => self.context_mut().toggle_detail(),
            Action::ToggleIcons => self.context_mut().toggle_icons(),
            Action::TogglePreview => self.mode = Mode::Preview,
            Action::CycleSort => self.context_mut().cycle_sort(),
            Action::ToggleReverse => self.context_mut().toggle_reverse(),
            Action::ToggleUsage => self.toggle_usage(),
            Action::CycleSizeBasis => self.cycle_size_basis(),
            Action::ToggleSelect => self.toggle_select(),
            Action::SelectAll => self.select_all(),
            Action::SelectRange => self.select_range(),
            Action::InvertSelection => self.invert_selection(),
            Action::Escape => self.escape(),
            Action::PasteCopy => self.paste(Transfer::Copy),
            Action::PasteMove => self.paste(Transfer::Move),
            Action::PasteLink => self.paste(Transfer::Link),
            Action::Duplicate => self.duplicate_current(),
            Action::StartCopyAs => self.start_named(PromptKind::CopyAs),
            Action::StartMoveAs => self.start_named(PromptKind::MoveAs),
            Action::StartFilter => self.start_filter(),
            Action::StartJump => self.start_jump(),
            Action::StartRename => self.start_named(PromptKind::Rename),
            Action::StartBatchRename => self.start_batch_rename(),
            Action::StartNew => self.start_new(),
            Action::StartDelete => self.start_delete(),
            Action::StartOpenWith => self.start_open_with(),
            Action::StartRemote => self.start_remote(),
            Action::JumpBookmark => self.mode = Mode::Bookmark(BookmarkIntent::Jump),
            Action::SetBookmark => self.mode = Mode::Bookmark(BookmarkIntent::Set),
            #[cfg(feature = "plugins")]
            Action::StartPlugin => self.mode = Mode::Plugin,
            Action::Edit => self.edit_current(),
            Action::Shell => self.effect = Some(Effect::Shell(self.context().cwd().to_path_buf())),
            Action::Help => self.mode = Mode::Help,
            Action::Reload => self.refresh(),
            Action::SwitchContext(index) => self.switch_context(index),
            Action::NextContext => self.switch_context((self.active + 1) % CONTEXT_COUNT),
            Action::QuitToCwd => {
                self.exit = Some(Exit::ChangeDir(self.context().cwd().to_path_buf()))
            }
            Action::Quit
            | Action::ToggleTypeToNav
            | Action::Stats
            | Action::Char(_)
            | Action::Backspace
            | Action::CursorLeft
            | Action::CursorRight
            | Action::Submit
            | Action::Cancel => {}
        }
    }

    fn move_page(&mut self, direction: isize) {
        let page = self.viewport.saturating_sub(1).max(1) as isize;
        self.context_mut().move_by(direction * page);
    }

    fn toggle_usage(&mut self) {
        let result = self.context_mut().toggle_usage();
        self.report(result);
    }

    fn cycle_size_basis(&mut self) {
        let result = self.context_mut().cycle_basis();
        self.report(result);
        let label = self.context().basis().label();
        self.notify(["sizes: ", label].concat());
    }
}
