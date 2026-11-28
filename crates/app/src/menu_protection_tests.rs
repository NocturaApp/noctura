//! Teste pentru textele meniului scutului: meniul nu are voie să scrie
//! „Ești protejat” sau „activă” când VPN-ul ori proxy-ul nu merg.

use noctura_torrent::Route;

use crate::menu_protection_words::{connection_words, drop_words, status_words};
use crate::player_shield::Shield;

#[test]
fn says_protected_only_when_the_route_works() {
    let vpn = Route::Interface("wg0".to_string());
    assert!(status_words(Shield::Protected, &vpn).2);
    assert!(!status_words(Shield::VpnDown, &vpn).2);
    assert!(!status_words(Shield::Direct, &Route::Direct).2);
}

#[test]
fn names_the_interface_and_the_proxy() {
    let vpn = Route::Interface("utun4".to_string());
    assert_eq!(
        connection_words(Shield::Protected, &vpn),
        "VPN (utun4) · activă"
    );
    assert_eq!(
        connection_words(Shield::VpnDown, &vpn),
        "VPN (utun4) · deconectată"
    );
    let proxy = Route::Socks5("127.0.0.1:1080".to_string());
    let words = connection_words(Shield::ProxyDown, &proxy);
    assert_eq!(words, "Proxy SOCKS5 (127.0.0.1:1080) · nu răspunde");
}

#[test]
fn direct_mode_has_nothing_to_drop() {
    assert!(drop_words(&Route::Direct, true).is_none());
    let vpn = Route::Interface("wg0".to_string());
    assert_eq!(
        drop_words(&vpn, true).map(|w| w.1),
        Some("Totul se oprește")
    );
}
