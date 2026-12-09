use std::env;
use std::path::PathBuf;

/// `%APPDATA%\wnn\plugins`, the Windows counterpart of nnn's `~/.config/nnn/plugins`.
pub fn plugin_directory() -> PathBuf {
    let base = env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_default();
    wnn_text::join(&wnn_text::join(&base, "wnn"), "plugins")
}
