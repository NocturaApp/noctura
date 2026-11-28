//! VPN-ul găsit singur, când câmpul „Conexiunea VPN” e gol. Pe macOS orice VPN
//! (WireGuard, OpenVPN, aplicațiile comerciale) apare ca `utunN`, iar numărul se
//! schimbă la reconectare; `wg0`, valoarea de dinainte, există doar pe Linux, deci
//! aplicația spunea „VPN deconectat” cu VPN-ul pornit. Folosim tunelul prin care
//! pleacă acum traficul spre internet.
//!
//! Tunelul se caută la verificarea rețelei (la 3 secunde, `noctura_net.rs`) și se
//! ține aici, ca la `layout.rs`: Setările îl citesc la desen fără să pornească un
//! proces la fiecare cadru.

use std::process::Command;
use std::sync::Mutex;

/// Începuturile de nume ale interfețelor-tunel; altceva (Wi-Fi, cablu) nu e VPN.
const TUNNELS: [&str; 5] = ["utun", "wg", "tun", "ppp", "ipsec"];

static FOUND: Mutex<String> = Mutex::new(String::new());

/// Tunelul găsit la ultima căutare; gol dacă niciun VPN nu duce traficul.
pub fn found() -> String {
    match FOUND.lock() {
        Ok(found) => found.clone(),
        Err(_) => String::new(),
    }
}

pub fn search() {
    let tunnel = tunnel_in_use().unwrap_or_default();
    if let Ok(mut found) = FOUND.lock() {
        *found = tunnel;
    }
}

fn tunnel_in_use() -> Option<String> {
    let name = route_interface()?;
    for prefix in TUNNELS {
        if name.starts_with(prefix) {
            return Some(name);
        }
    }
    None
}

/// `route get` doar citește tabela de rute a sistemului; nu trimite nimic pe rețea.
#[cfg(target_os = "macos")]
fn route_interface() -> Option<String> {
    let output = Command::new("/sbin/route")
        .args(["-n", "get", "1.1.1.1"])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    for line in text.lines() {
        if let Some(name) = line.trim().strip_prefix("interface:") {
            return Some(name.trim().to_string());
        }
    }
    None
}

/// Pe Linux, `ip route get` scrie „… dev wg0 …”.
#[cfg(target_os = "linux")]
fn route_interface() -> Option<String> {
    let output = Command::new("ip")
        .args(["route", "get", "1.1.1.1"])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    let mut words = text.split_whitespace();
    while let Some(word) = words.next() {
        if word == "dev" {
            return words.next().map(|name| name.to_string());
        }
    }
    None
}

/// Pe alte sisteme nu știm să citim rutele; omul scrie interfața de mână.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn route_interface() -> Option<String> {
    None
}
