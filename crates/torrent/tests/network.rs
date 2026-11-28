//! Pornirea motorului cu VPN, fără rețea: o interfață care lipsește dă eroarea
//! `Unprotected` (nu un motor care ar trimite direct), iar `lo0`, care există
//! mereu pe macOS, pornește motorul protejat.

use noctura_torrent::{Engine, Network, Protection, Route, Unprotected};

fn vpn(name: &str) -> Network {
    Network {
        route: Route::Interface(name.to_string()),
        kill_switch: true,
        vpn_dht: true,
        lsd: false,
    }
}

#[test]
fn a_missing_vpn_interface_refuses_to_start() {
    let cache = tempfile::tempdir().unwrap();
    let started = Engine::start(cache.path().to_path_buf(), &vpn("noctura-nu-exista0"));
    match started {
        Ok(_) => panic!("motorul a pornit fără VPN"),
        Err(error) => assert!(Unprotected::is(&error)),
    }
}

#[cfg(target_os = "macos")]
#[test]
fn an_interface_with_an_address_starts_protected() {
    let cache = tempfile::tempdir().unwrap();
    let engine = Engine::start(cache.path().to_path_buf(), &vpn("lo0")).unwrap();
    assert_eq!(engine.protection(), Protection::Protected);
    engine.stop();
}

#[test]
fn direct_mode_says_so() {
    let cache = tempfile::tempdir().unwrap();
    let engine = Engine::start(cache.path().to_path_buf(), &Network::direct()).unwrap();
    assert_eq!(engine.protection(), Protection::Direct);
}

/// Proxy-ul se verifică abia în bucla de la câteva secunde: întâi „căzut”, apoi
/// „protejat” când primește conexiunea.
#[test]
fn a_listening_proxy_becomes_protected() {
    let proxy = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("socks5://{}", proxy.local_addr().unwrap());
    let network = Network {
        route: Route::Socks5(url),
        kill_switch: true,
        vpn_dht: true,
        lsd: false,
    };
    let cache = tempfile::tempdir().unwrap();
    let engine = Engine::start(cache.path().to_path_buf(), &network).unwrap();
    let mut seen = engine.protection();
    for _ in 0..50 {
        if seen == Protection::Protected {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
        seen = engine.protection();
    }
    assert_eq!(seen, Protection::Protected);
}
