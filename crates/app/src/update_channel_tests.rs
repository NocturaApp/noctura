//! Teste pentru canalele de actualizări (`update_channel.rs`) și versiunile de
//! test cu numărul build-ului (`update_version.rs`).

use crate::update_channel::newest_release;
use crate::update_version::{is_newer, with_build};

#[test]
fn a_dev_build_carries_its_number() {
    assert_eq!(with_build("0.1.24", Some("57")), "0.1.24.57");
    assert_eq!(with_build("0.1.24", Some("")), "0.1.24");
    assert_eq!(with_build("0.1.24", None), "0.1.24");
}

#[test]
fn a_dev_build_sits_between_two_stable_versions() {
    assert!(is_newer("0.1.24.57", "0.1.24"));
    assert!(is_newer("0.1.24.58", "0.1.24.57"));
    assert!(is_newer("0.1.25", "0.1.24.57"));
    assert!(!is_newer("0.1.24", "0.1.24.57"));
}

#[test]
fn the_dev_channel_takes_the_highest_version() {
    let text = r#"[
        {"tag_name":"v0.1.24.58","html_url":"a","assets":[]},
        {"tag_name":"v0.1.25","html_url":"b","assets":[]},
        {"tag_name":"v0.1.24.57","html_url":"c","assets":[]}]"#;
    assert_eq!(newest_release(text).unwrap().version, "0.1.25");
}

#[test]
fn odd_tags_do_not_hide_a_good_one() {
    let text = r#"[
        {"tag_name":"nightly","html_url":"a","assets":[]},
        {"tag_name":"v0.1.24.58","html_url":"b","assets":[]}]"#;
    assert_eq!(newest_release(text).unwrap().version, "0.1.24.58");
    assert!(newest_release("[]").is_err());
}
