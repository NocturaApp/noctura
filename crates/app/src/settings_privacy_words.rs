//! Ce spune blocul de sus din fila Confidențialitate: titlul, ce văd ceilalți și
//! dacă e o veste bună. Separat de desen, ca textele pe moduri să se vadă dintr-o privire.

use crate::ip_check::IpSeen;
use crate::lang::tr;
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

/// Rezultatul testului de IP, ca propoziție după cea de mai sus.
pub fn ip_words(seen: &IpSeen) -> String {
    match seen {
        IpSeen::NotYet => String::new(),
        IpSeen::Asking => tr("Se verifică adresa văzută de internet…").to_string(),
        IpSeen::Seen(ip) => tr("Internetul vede acum adresa {}.").replace("{}", ip),
        IpSeen::Failed => tr("Nu am putut afla ce adresă vede internetul.").to_string(),
    }
}
