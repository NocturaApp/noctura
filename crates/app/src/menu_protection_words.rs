//! Textele meniului scutului, alese după starea reală a protecției: același semn
//! ca în player (`player_shield.rs`) și drumul aplicat acum (VPN, proxy, direct).
//! Separate de `menu_protection.rs`, ca desenul să rămână scurt.

use noctura_torrent::Route;

use crate::lang::tr;
use crate::player_shield::Shield;

/// Titlul, ce văd ceilalți și dacă e o veste bună.
pub fn status_words(shield: Shield, route: &Route) -> (&'static str, &'static str, bool) {
    match (shield, route) {
        (Shield::Protected, Route::Socks5(_)) => (
            "Ești protejat",
            "Ceilalți utilizatori văd adresa proxy-ului, nu pe a ta.",
            true,
        ),
        (Shield::Protected, _) => (
            "Ești protejat",
            "Ceilalți utilizatori văd adresa VPN-ului, nu pe a ta.",
            true,
        ),
        (Shield::VpnDown, _) => (
            "Nu ești protejat",
            "VPN-ul nu e conectat, așa că torentele nu pornesc până revine.",
            false,
        ),
        (Shield::ProxyDown, _) => (
            "Nu ești protejat",
            "Proxy-ul nu răspunde, așa că torentele nu se pot conecta.",
            false,
        ),
        (Shield::Direct, _) => (
            "Nu ești protejat",
            "Ceilalți utilizatori îți văd adresa IP reală.",
            false,
        ),
    }
}

/// Rândul „Conexiunea”: numele interfeței sau adresa proxy-ului și dacă merge.
pub fn connection_words(shield: Shield, route: &Route) -> String {
    let up = matches!(shield, Shield::Protected);
    let (pattern, name) = match (route, up) {
        (Route::Interface(name), _) if name.is_empty() => ("VPN · niciunul pornit", ""),
        (Route::Interface(name), true) => ("VPN ({}) · activă", name.as_str()),
        (Route::Interface(name), false) => ("VPN ({}) · deconectată", name.as_str()),
        (Route::Socks5(addr), true) => ("Proxy SOCKS5 ({}) · răspunde", addr.as_str()),
        (Route::Socks5(addr), false) => ("Proxy SOCKS5 ({}) · nu răspunde", addr.as_str()),
        (Route::Direct, _) => ("Direct, fără VPN", ""),
    };
    tr(pattern).replace("{}", name)
}

/// Al doilea rând: ce se întâmplă dacă protecția cade. Fără protecție, nimic de spus.
pub fn drop_words(route: &Route, kill_switch: bool) -> Option<(&'static str, &'static str)> {
    match (route, kill_switch) {
        (Route::Interface(_), true) => Some(("Dacă VPN-ul cade", "Totul se oprește")),
        (Route::Interface(_), false) => Some(("Dacă VPN-ul cade", "Kill switch-ul e oprit")),
        // librqbit nu ocolește un proxy căzut (vezi `guard.rs` din noctura-torrent).
        (Route::Socks5(_), _) => Some(("Dacă proxy-ul cade", "Torentele nu se pot conecta")),
        (Route::Direct, _) => None,
    }
}
