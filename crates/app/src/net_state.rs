//! Ce știe aplicația despre rețea: drumul ales în Setări, în forma motorului
//! (`Network`), și cât de protejat e acum utilizatorul, pentru semnul din player,
//! fila Confidențialitate și mesajul de kill switch.

use std::path::Path;

use noctura_torrent::{Engine, Network, Protection, Route, Unprotected};

use crate::noctura::Noctura;
use crate::prefs::{NetMode, Prefs};
use crate::vpn_auto::found;

/// Mesajul din player când protecția nu merge. Unul singur pentru VPN și proxy:
/// omul are de făcut același lucru, adică să verifice conexiunea.
pub const UNPROTECTED_NOTICE: &str = "Protecția nu merge acum (VPN-ul nu e conectat sau proxy-ul nu răspunde), așa că torrentul e oprit, ca să nu ți se vadă adresa IP. Verifică în Setări → Confidențialitate, apoi deschide filmul din nou.";

impl Prefs {
    pub fn network(&self) -> Network {
        let route = match self.net {
            NetMode::Vpn => Route::Interface(self.vpn_interface()),
            NetMode::Proxy => Route::Socks5(self.proxy.text.trim().to_string()),
            NetMode::Direct => Route::Direct,
        };
        Network {
            route,
            kill_switch: self.kill_switch,
            vpn_dht: self.dht,
            lsd: self.lsd,
        }
    }
}

impl Prefs {
    /// Interfața scrisă în Setări sau, cu câmpul gol, tunelul găsit (`vpn_auto.rs`).
    /// Un nume scris de mână rămâne același și când VPN-ul cade: kill switch-ul
    /// trebuie să oprească totul, nu să treacă pe altă interfață.
    fn vpn_interface(&self) -> String {
        let typed = self.interface.text.trim();
        match typed.is_empty() {
            true => found(),
            false => typed.to_string(),
        }
    }
}

impl Noctura {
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
        // Nu e o defecțiune: motorul pornește singur când apare VPN-ul (`noctura_net.rs`).
        Err(error) if Unprotected::is(&error) => {
            eprintln!(
                "noctura: aștept VPN-ul ({:?}) ca să pornesc torentele",
                network.route
            );
            None
        }
        Err(error) => {
            eprintln!("noctura: motorul de torrent n-a pornit: {error:#}");
            None
        }
    }
}
