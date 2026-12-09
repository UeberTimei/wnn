use crate::class::Class;
use crate::entry::Entry;

const BY_EXTENSION: [(&[&str], &str); 6] = [
    (
        &["png", "jpg", "jpeg", "gif", "bmp", "webp", "svg", "ico"],
        "📷",
    ),
    (&["mp3", "flac", "wav", "ogg", "m4a", "opus"], "🎵"),
    (&["mp4", "mkv", "avi", "mov", "webm"], "🎬"),
    (&["zip", "7z", "rar", "tar", "gz", "xz", "bz2", "zst"], "📦"),
    (&["txt", "md", "log", "rst"], "📝"),
    (
        &[
            "rs", "c", "h", "cpp", "py", "js", "ts", "go", "toml", "json",
        ],
        "💻",
    ),
];

impl Entry {
    pub fn icon(&self) -> &'static str {
        match self.class() {
            Class::Directory => "📁",
            Class::Symlink => "🔗",
            Class::Executable => "🚀",
            Class::Hidden | Class::Regular => self.extension_icon(),
        }
    }

    fn extension_icon(&self) -> &'static str {
        self.extension()
            .and_then(|extension| {
                BY_EXTENSION.iter().find(|(known, _)| {
                    known
                        .iter()
                        .any(|name| name.eq_ignore_ascii_case(extension))
                })
            })
            .map_or("📄", |(_, icon)| icon)
    }
}
