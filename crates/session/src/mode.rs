#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptKind {
    Rename,
    New,
    OpenWith,
    Remote,
    CopyAs,
    MoveAs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookmarkIntent {
    Jump,
    Set,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Browse,
    Filter,
    Jump,
    Prompt(PromptKind),
    ConfirmDelete,
    Bookmark(BookmarkIntent),
    #[cfg(feature = "plugins")]
    Plugin,
    Help,
    Preview,
}
