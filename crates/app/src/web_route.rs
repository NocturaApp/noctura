//! Pe ce drum pleacă cererile aplicației în afară de torente: cataloage, imagini,
//! subtitrări și căutare. Torentele merg doar prin VPN-ul ales, cu kill switch-ul
//! lui, dar catalogul trebuie să meargă și când VPN-ul e oprit. Atunci cererile
//! acestea pleacă direct: ele arată doar ce titluri răsfoiești, nu te pun într-un
//! swarm unde adresa ta e la vedere. Proxy-ul SOCKS5 rămâne pentru toate.
//! Pe Windows aplicația nu știe încă să lege cererile de VPN, deci pleacă direct;
//! un VPN pornit pentru tot sistemul le duce oricum prin el.

use noctura_torrent::{Network, Route, interface_up, route_http};
use reqwest::ClientBuilder;

/// Dacă cererile pot pleca pe drumul ales: cu VPN, doar cât interfața are adresă.
pub fn route_works(network: &Network) -> bool {
    match &network.route {
        Route::Interface(name) => interface_up(name),
        _ => true,
    }
}

/// Clientul HTTP, pe drumul ales dacă merge (`through`), altfel direct.
pub fn web_builder(network: &Network, through: bool) -> anyhow::Result<ClientBuilder> {
    let builder = reqwest::Client::builder();
    let can_bind = cfg!(any(target_os = "macos", target_os = "linux"));
    match &network.route {
        Route::Interface(_) if !through || !can_bind => Ok(builder),
        _ => route_http(builder, network),
    }
}
