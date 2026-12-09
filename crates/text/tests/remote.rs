use wnn_text::remote_target;

#[test]
fn a_bare_host_maps_to_its_home_share() {
    assert_eq!(remote_target("me@box"), r"\\sshfs\me@box\");
}

#[test]
fn a_relative_directory_stays_under_home() {
    assert_eq!(remote_target("me@box:src/wnn"), r"\\sshfs\me@box\src\wnn");
}

#[test]
fn an_absolute_directory_uses_the_root_share() {
    assert_eq!(
        remote_target("me@box:/etc/ssh"),
        r"\\sshfs.r\me@box\etc\ssh"
    );
}

#[test]
fn a_unc_path_is_kept_as_typed() {
    assert_eq!(remote_target(r"\\nas\media"), r"\\nas\media");
    assert_eq!(remote_target("//nas/media"), r"\\nas\media");
}

#[test]
fn surrounding_spaces_are_ignored() {
    assert_eq!(remote_target("  box  "), r"\\sshfs\box\");
}
