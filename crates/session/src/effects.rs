use std::path::PathBuf;

/// Work the session cannot do itself because it needs the terminal or other processes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    OpenDefault(PathBuf),
    Edit(PathBuf),
    OpenWith {
        command: String,
        path: PathBuf,
    },
    #[cfg(feature = "plugins")]
    Plugin(char),
    Shell(PathBuf),
    BatchRename(Vec<PathBuf>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Exit {
    Plain,
    ChangeDir(PathBuf),
    Pick(Vec<PathBuf>),
}
