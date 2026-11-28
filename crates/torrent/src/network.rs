//! Pe unde ies torentele în rețea (PLAN.md, secțiunea 5): direct, legate doar de
//! interfața VPN aleasă, sau prin proxy SOCKS5. Sesiunea librqbit e mereu fără UPnP
//! și fără conexiuni primite; descoperirea locală doar ascultă, dacă e pornită. DHT pornește doar prin VPN, dacă nu e oprit în Setări
//! (`vpn_dht`);
//! direct și prin proxy peers vin doar de la trackerele din torrent, deci acolo un
//! magnet fără trackere nu poate porni.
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
use librqbit::{ConnectionOptions, DhtSessionConfig, SessionOptions};

/// Cât trimitem altora cât timp se uită utilizatorul (PLAN.md, secțiunea 7): 1 MB/s,
/// ca upload-ul să nu încetinească bucățile de care are nevoie playerul.
pub const UPLOAD_LIMIT: u32 = 1024 * 1024;

/// Câte streamuri și scrieri pe disc pot aștepta deodată; vezi `session_options`.
const BLOCKING_SLOTS: usize = 64;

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
    /// DHT doar pe drumul prin VPN (`vpn_dht`); direct și prin proxy rămâne oprit oricum.
    pub vpn_dht: bool,
    /// Descoperirea locală (LSD): doar ascultăm, nu ne anunțăm; prin proxy, oprită.
    pub lsd: bool,
}

impl Network {
    /// Fără protecție; pentru teste și exemple.
    pub fn direct() -> Network {
        Network {
            route: Route::Direct,
            kill_switch: false,
            vpn_dht: true,
            lsd: false,
        }
    }
}

pub fn session_options(network: &Network) -> SessionOptions {
    let mut options = SessionOptions {
        // Fără DHT direct: altfel adresa reală ajunge la mii de noduri necunoscute.
        dht: None,
        // `listen: None` înseamnă fără port deschis, deci și fără UPnP/NAT-PMP și
        // fără uTP: ne conectăm noi la peers, prin TCP, nimeni nu se conectează la noi.
        listen: None,
        // Fără port deschis doar ascultăm ce anunță alții din rețeaua de acasă;
        // noi nu anunțăm nimic. Prin proxy ar fi UDP pe lângă el, deci rămâne oprită.
        disable_local_service_discovery: !network.lsd || matches!(network.route, Route::Socks5(_)),
        // Fără `persistence`: biblioteca (PLAN.md, secțiunea 8) ține minte
        // torentele, nu librqbit.
        persistence: None,
        ratelimits: LimitsConfig {
            upload_bps: NonZeroU32::new(UPLOAD_LIMIT),
            download_bps: None,
        },
        // Fiecare stream deschis (o cerere HTTP a playerului) ține un loc din acest
        // număr cât trăiește, iar scrierea pe disc a bucăților are nevoie tot de un
        // loc. Cu cele 8 implicite, 8 cereri care așteaptă bucăți opresc de tot
        // descărcarea, deci și cererile: am văzut-o, 0% cu 39 de peers. Cu 64 nu se
        // ajunge acolo; tokio ține oricum firele de așteptare separat.
        runtime_worker_threads: Some(BLOCKING_SLOTS),
        ..Default::default()
    };
    match &network.route {
        Route::Direct => {}
        // librqbit leagă de interfață peers, trackerele și clientul lui HTTP.
        Route::Interface(name) => {
            options.bind_device_name = Some(name.clone());
            if network.vpn_dht {
                options.dht = Some(vpn_dht());
            }
        }
        Route::Socks5(url) => {
            options.connect = Some(ConnectionOptions {
                proxy_url: Some(url.clone()),
                ..Default::default()
            })
        }
    }
    options
}

/// DHT găsește peers și pentru torentele cu trackere slabe. Îl pornim doar prin VPN:
/// librqbit leagă și socket-ul DHT de interfața aleasă, deci nodurile văd adresa
/// VPN-ului. Prin proxy ar ocoli proxy-ul (DHT e UDP), iar direct ar arăta adresa
/// reală la mii de noduri. Fără port deschis doar căutăm peers, nu ne anunțăm.
/// Fără `persistence`: nu scriem starea DHT pe disc, în afara cache-ului.
fn vpn_dht() -> DhtSessionConfig {
    DhtSessionConfig {
        persistence: None,
        ..Default::default()
    }
}
