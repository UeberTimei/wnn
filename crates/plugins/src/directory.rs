use std::env;
use std::path::PathBuf;

/// `%APPDATA%\wnn\plugins`, the Windows counterpart of nnn's `~/.config/nnn/plugins`.
pub fn plugin_directory() -> PathBuf {
    let base = env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|home| home.join(".config")))
        .unwrap_or_default();
    base.join("wnn").join("plugins")
}
