//! Ce spune blocul de sus din fila Confidențialitate: titlul, ce văd ceilalți și
//! dacă e o veste bună. Separat de desen, ca textele pe moduri să se vadă dintr-o privire.

use crate::noctura::Noctura;
use crate::prefs::NetMode;

/// Titlul, ce văd ceilalți și dacă e o veste bună, după modul ales și starea lui.
pub fn status_words(noctura: &Noctura) -> (&'static str, &'static str, bool) {
    let down = noctura.prefs.network() == noctura.network && noctura.unprotected();
    match (noctura.prefs.net, down) {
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
