//! Ce spune blocul de sus din fila Confidențialitate: titlul, ce văd ceilalți și
//! dacă e o veste bună. Separat de desen, ca textele pe moduri să se vadă dintr-o privire.

use crate::prefs::NetMode;
use crate::swell::Swell;

/// Titlul, ce văd ceilalți și dacă e o veste bună, după modul ales și starea lui.
pub fn status_words(swell: &Swell) -> (&'static str, &'static str, bool) {
    let down = swell.prefs.network() == swell.network && swell.unprotected();
    match (swell.prefs.net, down) {
        (NetMode::Vpn, false) => (
            "Ești protejat",
            "Ceilalți utilizatori văd adresa VPN-ului, nu pe a ta.",
            true,
        ),
        (NetMode::Proxy, false) => (
            "Ești protejat",
            "Ceilalți utilizatori văd adresa proxy-ului, nu pe a ta.",
            true,
        ),
        (NetMode::Vpn, true) => (
            "Nu ești protejat",
            "VPN-ul nu e conectat, așa că torentele nu pornesc până revine.",
            false,
        ),
        (NetMode::Proxy, true) => (
            "Nu ești protejat",
            "Proxy-ul nu răspunde, așa că torentele nu se pot conecta.",
            false,
        ),
        (NetMode::Direct, _) => (
            "Nu ești protejat",
            "Ceilalți utilizatori îți văd adresa IP reală.",
            false,
        ),
    }
}
