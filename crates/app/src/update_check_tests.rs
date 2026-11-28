//! Teste pentru compararea versiunilor din `update_check.rs`.

use crate::update_check::is_newer;

#[test]
fn a_higher_number_is_newer() {
    assert!(is_newer("0.2.0", "0.1.0"));
    assert!(is_newer("0.10.0", "0.9.3"));
    assert!(is_newer("1.0.0", "0.99.99"));
}

#[test]
fn the_same_or_older_is_not_newer() {
    assert!(!is_newer("0.1.0", "0.1.0"));
    assert!(!is_newer("0.1.0", "0.2.0"));
}

#[test]
fn odd_tags_are_never_newer() {
    assert!(!is_newer("0.2.0-beta", "0.1.0"));
    assert!(!is_newer("", "0.1.0"));
}
