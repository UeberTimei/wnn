use wnn_plugins::Bindings;

#[test]
fn looks_up_a_plugin_by_its_key() {
    let bindings = Bindings::parse("f:finder;o:fzopen");
    assert_eq!(bindings.lookup('o'), Some("fzopen"));
}

#[test]
fn unknown_keys_have_no_plugin() {
    assert_eq!(Bindings::parse("f:finder").lookup('x'), None);
}

#[test]
fn values_may_contain_colons_and_slashes() {
    let bindings = Bindings::parse("g:personal/a:b");
    assert_eq!(bindings.lookup('g'), Some("personal/a:b"));
}

#[test]
fn malformed_entries_are_skipped() {
    let bindings = Bindings::parse(";fx;h:;k:keep");
    assert_eq!(bindings.lookup('f'), None);
    assert_eq!(bindings.lookup('h'), None);
    assert_eq!(bindings.lookup('k'), Some("keep"));
}
