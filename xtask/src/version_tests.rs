use crate::version::parse;

#[test]
fn reads_the_package_version() {
    let manifest = "[package]\nname = \"wnn\"\nversion = \"0.4.4\"\nedition = \"2021\"\n";
    assert_eq!(parse(manifest).as_deref(), Some("0.4.4"));
}

#[test]
fn ignores_dependency_tables_without_a_version_line() {
    assert_eq!(
        parse("[dependencies]\nwnn-tui = { path = \"../tui\" }\n"),
        None
    );
}
