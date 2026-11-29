//! Pe ce drumuri încearcă actualizarea, pe rând: întâi cel ales în
//! Confidențialitate, apoi, doar în modul VPN, direct. Un tunel VPN poate avea
//! adresă fără să ducă trafic (se conectează, tocmai a căzut), iar atunci și
//! întrebarea către GitHub, și descărcarea expirau; aplicația rămânea pe versiunea
//! veche până puneai „direct”. Ca la catalog (`web_route.rs`), cererea arată doar
//! că folosești Noctura, nu ce vezi. Proxy-ul rămâne pentru toate.

use noctura_torrent::{Network, Route};

use crate::web::{CONNECT_TIMEOUT, TIMEOUT, USER_AGENT, Web};

pub fn update_clients(web: &Web, network: &Network) -> Vec<reqwest::Client> {
    let mut clients = vec![web.http.clone()];
    // Fără `through`, clientul web pleacă deja direct.
    let vpn = matches!(network.route, Route::Interface(_));
    if vpn && web.through {
        if let Some(direct) = direct_client() {
            clients.push(direct);
        }
    }
    clients
}

fn direct_client() -> Option<reqwest::Client> {
    let built = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(TIMEOUT)
        .connect_timeout(CONNECT_TIMEOUT)
        .build();
    match built {
        Ok(client) => Some(client),
        Err(error) => {
            eprintln!("noctura: clientul direct pentru actualizare n-a pornit: {error:#}");
            None
        }
    }
}
