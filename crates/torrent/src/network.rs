//! Setările de rețea ale sesiunii librqbit, după PLAN.md (secțiunea 5): fără DHT,
//! fără LSD, fără UPnP și fără conexiuni primite. Peers vin doar de la trackerele
//! din torrent, deci un magnet fără trackere nu poate porni.
//!
//! Ce nu poate opri librqbit 9.1 (de verificat la fiecare versiune nouă):
//! - PEX: schimbă liste de peers cu ceilalți mereu, fără opțiune de oprire;
//! - trackerele UDP din torrent sunt contactate chiar și cu proxy SOCKS5;
//! - criptarea MSE/PE nu există deloc: conexiunile cu peers sunt necriptate;
//! - legarea de interfață (`bind_device_name`) merge pe macOS și Linux, nu pe Windows.

use std::num::NonZeroU32;

use librqbit::SessionOptions;
use librqbit::limits::LimitsConfig;

/// Cât trimitem altora cât timp se uită utilizatorul (PLAN.md, secțiunea 7): 1 MB/s,
/// ca upload-ul să nu încetinească bucățile de care are nevoie playerul.
pub const UPLOAD_LIMIT: u32 = 1024 * 1024;

pub fn session_options() -> SessionOptions {
    // TODO(PLAN.md, secțiunea 5): acum modul e „direct”. Pentru VPN punem aici
    // `bind_device_name` (interfața, de exemplu `wg0`), iar pentru proxy
    // `connect.proxy_url` (`socks5://…`), plus kill switch-ul din `net/`.
    SessionOptions {
        // Fără DHT: altfel adresa noastră ajunge la mii de noduri necunoscute.
        dht: None,
        // `listen: None` înseamnă fără port deschis, deci și fără UPnP/NAT-PMP:
        // ne conectăm noi la peers, nimeni nu se conectează la noi.
        listen: None,
        disable_local_service_discovery: true,
        // Fără `persistence`: biblioteca (PLAN.md, secțiunea 8) va ține minte
        // torrentele, nu librqbit.
        persistence: None,
        ratelimits: LimitsConfig {
            upload_bps: NonZeroU32::new(UPLOAD_LIMIT),
            download_bps: None,
        },
        ..Default::default()
    }
}
