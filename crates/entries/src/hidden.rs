const HIDDEN: u32 = 0x2;
const SYSTEM: u32 = 0x4;

pub fn is_hidden(name: &str, attributes: u32) -> bool {
    name.starts_with('.') || attributes & (HIDDEN | SYSTEM) != 0
}
