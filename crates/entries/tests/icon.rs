mod support;

use support::{entry, names};
use wnn_entries::Kind;

#[test]
fn icons_follow_class_then_extension() {
    let entries = vec![
        entry("d", Kind::Dir, 0),
        entry("setup.EXE", Kind::File, 0),
        entry("song.mp3", Kind::File, 0),
        entry("notes.md", Kind::File, 0),
        entry("blob.bin", Kind::File, 0),
    ];
    let icons: Vec<_> = entries.iter().map(|entry| entry.icon()).collect();
    assert_eq!(
        names(&entries),
        ["d", "setup.EXE", "song.mp3", "notes.md", "blob.bin"]
    );
    assert_eq!(icons, ["📁", "🚀", "🎵", "📝", "📄"]);
}
