#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptKind {
    Rename,
    New,
    OpenWith,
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
    Prompt(PromptKind),
    ConfirmDelete,
    Bookmark(BookmarkIntent),
    Plugin,
    Help,
}
