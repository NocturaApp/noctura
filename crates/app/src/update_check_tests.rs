//! Teste pentru compararea versiunilor (`update_version.rs`) și citirea release-ului (`update_check.rs`).

use crate::update_check::parse_release;
use crate::update_version::is_newer;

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

#[test]
fn a_release_keeps_its_files() {
    let text = r#"{"tag_name":"v0.1.4","html_url":"https://github.com/x/releases/tag/v0.1.4",
        "assets":[{"name":"noctura-macos-arm64.zip","size":42,
        "browser_download_url":"https://example.com/m.zip","digest":"sha256:ab"},
        {"name":"Noctura-x86_64.AppImage","size":7,"browser_download_url":"https://example.com/a"}]}"#;
    let release = parse_release(text).unwrap();
    assert_eq!(release.version, "0.1.4");
    let mac = release.asset("noctura-macos-arm64.zip").unwrap();
    assert_eq!(mac.size, 42);
    assert_eq!(mac.digest.as_deref(), Some("sha256:ab"));
    // Release-urile vechi n-au sha256; se verifică atunci doar mărimea.
    assert!(
        release
            .asset("Noctura-x86_64.AppImage")
            .unwrap()
            .digest
            .is_none()
    );
    assert!(release.asset("noctura-windows-x64.zip").is_none());
}

#[test]
fn a_release_waits_for_this_systems_file() {
    // Windows și Linux s-au publicat, Mac-ul încă se construiește.
    let text = r#"{"tag_name":"v0.1.24","html_url":"https://example.com",
        "assets":[{"name":"noctura-windows-x64.zip","size":1,"browser_download_url":"https://example.com/w"},
        {"name":"noctura-linux-x64.tar.gz","size":1,"browser_download_url":"https://example.com/l"}]}"#;
    let release = parse_release(text).unwrap();
    assert!(release.is_ready_for(Some("noctura-windows-x64.zip")));
    assert!(release.is_ready_for(Some("noctura-linux-x64.tar.gz")));
    assert!(!release.is_ready_for(Some("noctura-macos-arm64.zip")));
    // Un sistem fără pachet al lui nu are după ce aștepta.
    assert!(release.is_ready_for(None));
}
