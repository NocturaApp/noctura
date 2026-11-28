//! Merge protecția acum? Pentru VPN: interfața există și are o adresă adevărată.
//! Pentru proxy: el primește o conexiune TCP. Lista interfețelor vine din
//! `network-interface`, pe care îl folosește deja librqbit, deci nu e cod nou.

use std::net::IpAddr;
use std::time::Duration;

use network_interface::{Addr, NetworkInterface, NetworkInterfaceConfig};
use tokio::net::TcpStream;
use url::Url;

use crate::network::Route;

/// Un proxy care nu răspunde în atât e considerat oprit.
const PROXY_TIMEOUT: Duration = Duration::from_secs(3);

pub async fn healthy(route: &Route) -> bool {
    match route {
        Route::Direct => true,
        Route::Interface(name) => interface_up(name),
        Route::Socks5(url) => proxy_up(url).await,
    }
}

/// O interfață WireGuard fără adresă (sau doar cu una locală, `fe80::`) există,
/// dar nu duce nicăieri, deci nu ne protejează.
pub fn interface_up(name: &str) -> bool {
    let all = match NetworkInterface::show() {
        Ok(all) => all,
        Err(error) => {
            eprintln!("noctura-torrent: nu pot citi interfețele de rețea: {error}");
            return false;
        }
    };
    for interface in all {
        if interface.name != name {
            continue;
        }
        for addr in &interface.addr {
            if usable(addr) {
                return true;
            }
        }
    }
    false
}

fn usable(addr: &Addr) -> bool {
    let ip = match addr {
        Addr::V4(v4) => IpAddr::V4(v4.ip),
        Addr::V6(v6) => IpAddr::V6(v6.ip),
    };
    match ip {
        IpAddr::V4(v4) => !v4.is_unspecified() && !v4.is_link_local(),
        IpAddr::V6(v6) => !v6.is_unspecified() && !v6.is_unicast_link_local(),
    }
}

async fn proxy_up(url: &str) -> bool {
    let Ok(url) = Url::parse(url) else {
        return false;
    };
    let (Some(host), Some(port)) = (url.host_str(), url.port()) else {
        return false;
    };
    let connect = TcpStream::connect((host, port));
    matches!(
        tokio::time::timeout(PROXY_TIMEOUT, connect).await,
        Ok(Ok(_))
    )
}
