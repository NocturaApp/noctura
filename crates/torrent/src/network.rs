//! Pe unde ies torentele în rețea (PLAN.md, secțiunea 5): direct, legate doar de
//! interfața VPN aleasă, sau prin proxy SOCKS5. Sesiunea librqbit e mereu fără DHT,
//! fără LSD, fără UPnP și fără conexiuni primite, deci peers vin doar de la
//! trackerele din torrent; un magnet fără trackere nu poate porni.
//!
//! Ce nu poate opri librqbit 9.1 (de verificat la fiecare versiune nouă):
//! - PEX: schimbă liste de peers cu ceilalți mereu, fără opțiune de oprire;
//! - cu proxy SOCKS5, trackerele UDP din torrent sunt contactate direct, pe lângă
//!   proxy, deci trackerul vede adresa reală (doar TCP trece prin proxy);
//! - criptarea MSE/PE nu există deloc: conexiunile cu peers sunt necriptate;
//! - legarea de interfață (`bind_device_name`) merge pe macOS și Linux, nu pe
//!   Windows; numele de domenii (DNS) se află tot prin sistem, nu prin interfață.

use std::num::NonZeroU32;

use librqbit::limits::LimitsConfig;
use librqbit::{ConnectionOptions, SessionOptions};

/// Cât trimitem altora cât timp se uită utilizatorul (PLAN.md, secțiunea 7): 1 MB/s,
/// ca upload-ul să nu încetinească bucățile de care are nevoie playerul.
pub const UPLOAD_LIMIT: u32 = 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub enum Route {
    /// Fără protecție: ceilalți văd adresa IP reală.
    Direct,
    /// Doar prin interfața dată, de exemplu `wg0` sau `utun4`.
    Interface(String),
    /// Prin proxy, de exemplu `socks5://127.0.0.1:1080`.
    Socks5(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Network {
    pub route: Route,
    /// Cu interfață VPN: dacă ea cade, torentele se pun pe pauză (vezi `watch.rs`).
    pub kill_switch: bool,
}

impl Network {
    /// Fără protecție; pentru teste și exemple.
    pub fn direct() -> Network {
        Network {
            route: Route::Direct,
            kill_switch: false,
        }
    }
}

pub fn session_options(network: &Network) -> SessionOptions {
    let mut options = SessionOptions {
        // Fără DHT: altfel adresa noastră ajunge la mii de noduri necunoscute.
        dht: None,
        // `listen: None` înseamnă fără port deschis, deci și fără UPnP/NAT-PMP și
        // fără uTP: ne conectăm noi la peers, prin TCP, nimeni nu se conectează la noi.
        listen: None,
        disable_local_service_discovery: true,
        // Fără `persistence`: biblioteca (PLAN.md, secțiunea 8) ține minte
        // torentele, nu librqbit.
        persistence: None,
        ratelimits: LimitsConfig {
            upload_bps: NonZeroU32::new(UPLOAD_LIMIT),
            download_bps: None,
        },
        ..Default::default()
    };
    match &network.route {
        Route::Direct => {}
        // librqbit leagă de interfață peers, trackerele și clientul lui HTTP.
        Route::Interface(name) => options.bind_device_name = Some(name.clone()),
        Route::Socks5(url) => {
            options.connect = Some(ConnectionOptions {
                proxy_url: Some(url.clone()),
                ..Default::default()
            })
        }
    }
    options
}
