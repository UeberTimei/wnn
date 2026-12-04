use wnn_opener::split_command;

#[test]
fn splits_program_and_arguments() {
    let (program, arguments) = split_command("nvim -R  +10").unwrap();
    assert_eq!(program, "nvim");
    assert_eq!(arguments, ["-R", "+10"]);
}

#[test]
fn quotes_keep_spaces_together() {
    let (program, arguments) = split_command(r#""C:\Program Files\Vim\vim.exe" --clean"#).unwrap();
    assert_eq!(program, r"C:\Program Files\Vim\vim.exe");
    assert_eq!(arguments, ["--clean"]);
}

#[test]
fn blank_input_has_no_program() {
    assert!(split_command("   ").is_none());
    assert!(split_command("").is_none());
}

#[test]
fn empty_quotes_make_an_empty_argument() {
    let (_, arguments) = split_command(r#"tool """#).unwrap();
    assert_eq!(arguments, [""]);
}
