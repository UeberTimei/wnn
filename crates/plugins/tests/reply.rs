use std::path::PathBuf;

use wnn_plugins::{Reply, Request};

fn change_dir(path: &str) -> Option<Request> {
    Some(Request::ChangeDir(PathBuf::from(path)))
}

#[test]
fn change_dir_request_in_the_current_context() {
    let reply = Reply::parse(r"0cC:\Users\me");
    assert_eq!(reply.request, change_dir(r"C:\Users\me"));
    assert_eq!(reply.context, None);
    assert!(!reply.clear_selection);
}

#[test]
fn leading_dash_clears_the_selection() {
    assert!(Reply::parse(r"-0cC:\").clear_selection);
}

#[test]
fn digit_selects_a_context() {
    assert_eq!(Reply::parse(r"3cC:\").context, Some(2));
}

#[test]
fn open_request_carries_the_file() {
    let reply = Reply::parse("0oC:\\dir\\file.txt\n");
    assert_eq!(
        reply.request,
        Some(Request::Open(PathBuf::from(r"C:\dir\file.txt")))
    );
}

#[test]
fn posix_drive_paths_are_converted() {
    assert_eq!(
        Reply::parse("0c/c/Users/me").request,
        change_dir(r"C:\Users\me")
    );
}

#[test]
fn bare_posix_drive_becomes_the_drive_root() {
    assert_eq!(Reply::parse("0c/d").request, change_dir(r"D:\"));
}

#[test]
fn relative_paths_and_unknown_operations_are_ignored() {
    assert_eq!(Reply::parse("0cdir").request, None);
    assert_eq!(Reply::parse(r"0zC:\").request, None);
    assert_eq!(Reply::parse("").request, None);
}
