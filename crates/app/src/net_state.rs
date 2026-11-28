//! Ce știe aplicația despre rețea: drumul ales în Setări, în forma motorului
//! (`Network`), și cât de protejat e acum utilizatorul, pentru semnul din player,
//! fila Confidențialitate și mesajul de kill switch.

use std::path::Path;

use swell_torrent::{Engine, Network, Protection, Route, Unprotected};

use crate::prefs::{NetMode, Prefs};
use crate::swell::Swell;

/// Mesajul din player când protecția nu merge. Unul singur pentru VPN și proxy:
/// omul are de făcut același lucru, adică să verifice conexiunea.
pub const UNPROTECTED_NOTICE: &str = "Protecția nu merge acum (VPN-ul nu e conectat sau proxy-ul nu răspunde), așa că torrentul e oprit, ca să nu ți se vadă adresa IP. Verifică în Setări → Confidențialitate, apoi deschide filmul din nou.";

impl Prefs {
    pub fn network(&self) -> Network {
        let route = match self.net {
            NetMode::Vpn => Route::Interface(self.interface.text.trim().to_string()),
            NetMode::Proxy => Route::Socks5(self.proxy.text.trim().to_string()),
            NetMode::Direct => Route::Direct,
        };
        Network {
            route,
            kill_switch: self.kill_switch,
        }
    }
}

impl Swell {
    /// Fără motor (de exemplu VPN-ul lipsea la pornire), doar modul direct e „direct”.
    pub fn protection(&self) -> Protection {
        match (&self.torrents, &self.network.route) {
            (Some(engine), _) => engine.protection(),
            (None, Route::Direct) => Protection::Direct,
            (None, _) => Protection::Down,
        }
    }

    /// VPN-ul sau proxy-ul ales nu merge acum.
    pub fn unprotected(&self) -> bool {
        matches!(
            self.protection(),
            Protection::Down | Protection::NeedsRestart
        )
    }
}

/// Pornește motorul de torrent în `folder` (vezi `cache_dir.rs`); nu iese în rețea,
/// deci nu ține fereastra pe loc.
pub fn start_torrents(folder: &Path, network: &Network) -> Option<Engine> {
    match Engine::start(folder.to_path_buf(), network) {
        Ok(engine) => Some(engine),
        // Nu e o defecțiune: motorul pornește singur când apare VPN-ul (`swell_net.rs`).
        Err(error) if Unprotected::is(&error) => {
            eprintln!(
                "swell: aștept VPN-ul ({:?}) ca să pornesc torentele",
                network.route
            );
            None
        }
        Err(error) => {
            eprintln!("swell: motorul de torrent n-a pornit: {error:#}");
            None
        }
    }
}
