//! Rândul „Conexiune” din „Detalii stream”: pe unde trec torentele chiar acum,
//! cu aceleași cuvinte ca în Setări. Urmează semnul din colț (`player_shield.rs`):
//! „activă” doar când VPN-ul sau proxy-ul chiar merg, nu doar pentru că sunt alese.

use noctura_torrent::{Protection, Route};

use crate::lang::tr;
use crate::noctura::Noctura;

/// Aflată înainte de desen, ca semnul din colț (playerul ține `Noctura` împrumutat).
pub fn connection(noctura: &Noctura) -> String {
    let up = matches!(noctura.protection(), Protection::Protected);
    let (text, name) = match (&noctura.network.route, up) {
        (Route::Direct, _) => return tr("Directă · fără VPN").to_string(),
        (Route::Interface(name), true) => ("VPN ({}) · activă", name),
        (Route::Interface(name), false) => ("VPN ({}) · deconectată", name),
        (Route::Socks5(address), true) => ("Proxy SOCKS5 ({}) · răspunde", address),
        (Route::Socks5(address), false) => ("Proxy SOCKS5 ({}) · nu răspunde", address),
    };
    tr(text).replace("{}", name)
}
