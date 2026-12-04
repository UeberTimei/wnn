use wnn_win32::lower_utf16;

pub fn lowercase(text: &str) -> String {
    if text.is_ascii() {
        return text.to_ascii_lowercase();
    }
    let wide: Vec<u16> = text.encode_utf16().collect();
    String::from_utf16_lossy(&lower_utf16(&wide))
}
