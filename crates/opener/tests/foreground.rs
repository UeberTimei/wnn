use std::env::temp_dir;
use std::fs;
use std::io::ErrorKind;

use wnn_opener::run_foreground;

#[test]
fn waits_for_the_program_and_runs_it_in_the_given_directory() {
    let directory = temp_dir().join("wnn-opener-foreground");
    fs::create_dir_all(&directory).unwrap();
    let marker = directory.join("marker.txt");
    let _ = fs::remove_file(&marker);

    run_foreground("cmd /C echo done> marker.txt", None, &directory).unwrap();

    assert!(marker.is_file());
    fs::remove_dir_all(&directory).unwrap();
}

#[test]
fn reports_a_missing_program() {
    let error = run_foreground("wnn-no-such-program-xyz", None, &temp_dir()).unwrap_err();

    assert_eq!(error.kind(), ErrorKind::NotFound);
}
