use crate::scoop_manifest::render;

#[test]
fn fills_in_version_url_and_hash() {
    let manifest = render("0.4.4", "abc123");
    assert!(manifest.contains("\"version\": \"0.4.4\""));
    assert!(manifest.contains("\"hash\": \"abc123\""));
    assert!(manifest.contains(
        "https://github.com/UeberTimei/wnn/releases/download/v0.4.4/wnn-0.4.4-x86_64-pc-windows-msvc.zip"
    ));
}

#[test]
fn leaves_no_placeholder_behind() {
    assert!(!render("0.4.4", "abc123").contains('@'));
}
