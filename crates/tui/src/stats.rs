use wnn_entries::Entry;
use wnn_text::decimal;

use crate::format::format_time;

pub fn stats_line(entry: &Entry) -> String {
    let readonly = if entry.readonly { " readonly" } else { "" };
    [
        " ",
        &entry.name,
        ": ",
        &decimal(entry.size),
        " B",
        readonly,
        "  created ",
        &format_time(entry.created),
        "  accessed ",
        &format_time(entry.accessed),
        "  modified ",
        &format_time(entry.modified),
    ]
    .concat()
}
