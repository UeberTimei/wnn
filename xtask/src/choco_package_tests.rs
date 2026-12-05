use crate::choco_package::{render_nuspec, render_verification};

#[test]
fn nuspec_carries_the_version() {
    let nuspec = render_nuspec("0.4.4");
    assert!(nuspec.contains("<version>0.4.4</version>"));
    assert!(!nuspec.contains('@'));
}

#[test]
fn verification_states_the_checksum() {
    let text = render_verification("0.4.4", "abc123");
    assert!(text.contains("abc123"));
    assert!(!text.contains('@'));
}
