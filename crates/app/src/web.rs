//! Ce trimite aplicația pe internet, în afară de torrente: căutarea în surse,
//! metadatele și miniaturile de pe Internet Archive. Totul merge pe un runtime
//! tokio mic, al aplicației, ca fereastra să nu aștepte niciodată rețeaua sau
//! discul. Răspunsurile se întorc pe canale `oneshot`, pe care GPUI le așteaptă în
//! `cx.spawn`, la fel ca la motorul de torrent (`noctura_movie.rs`). Cererile pleacă
//! pe drumul ales (VPN, proxy sau direct), după `Network`, iar cu VPN-ul oprit
//! pleacă direct (vezi `web_route.rs`). La un mod nou, `Web` se pornește din nou
//! (vezi `noctura_net.rs`).

use std::path::PathBuf;
use std::time::Duration;

use noctura_indexers::Searcher;
use noctura_torrent::Network;
use tokio::runtime::Runtime;

use crate::web_route::{route_works, web_builder};

/// Un nume generic, fără nimic despre utilizator sau sistemul lui, ca la căutare.
pub const USER_AGENT: &str = "Noctura/0.1";
/// Metadatele și miniaturile sunt mici; o cerere mai lungă de atât e o problemă.
pub const TIMEOUT: Duration = Duration::from_secs(20);
/// Un tunel VPN fără trafic nu răspunde deloc; descărcarea actualizării, care are
/// voie la 30 de minute, ar aștepta altfel cât ține sistemul conexiunea deschisă.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

pub struct Web {
    pub runtime: Runtime,
    /// Pentru metadate și miniaturi; se clonează ieftin în fiecare task.
    pub http: reqwest::Client,
    pub searcher: Searcher,
    /// Cererile pleacă pe drumul ales (VPN-ul merge), nu direct.
    pub through: bool,
}

impl Web {
    /// Fără runtime aplicația merge mai departe, doar fără căutare și rânduri noi.
    pub fn start(network: &Network) -> Option<Web> {
        match build(network) {
            Ok(web) => Some(web),
            Err(error) => {
                eprintln!("noctura: căutarea n-a pornit: {error:#}");
                None
            }
        }
    }

    /// La câteva secunde (`noctura_net.rs`): VPN-ul a căzut sau a revenit, deci
    /// clientul trece pe drumul care merge acum.
    pub fn follow(&mut self, network: &Network) {
        let through = route_works(network);
        if through == self.through {
            return;
        }
        match clients(network, through) {
            Ok((http, searcher)) => {
                eprintln!("noctura: cererile web pleacă acum prin VPN: {through}");
                (self.http, self.searcher, self.through) = (http, searcher, through);
            }
            Err(error) => eprintln!("noctura: clientul web nu s-a schimbat: {error:#}"),
        }
    }
}

fn build(network: &Network) -> anyhow::Result<Web> {
    // Două fire ajung: cererile așteaptă aproape tot timpul rețeaua.
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_name("noctura-web")
        .enable_all()
        .build()?;
    let through = route_works(network);
    let (http, searcher) = clients(network, through)?;
    Ok(Web {
        runtime,
        http,
        searcher,
        through,
    })
}

fn clients(network: &Network, through: bool) -> anyhow::Result<(reqwest::Client, Searcher)> {
    let http = web_builder(network, through)?
        .user_agent(USER_AGENT)
        .timeout(TIMEOUT)
        .connect_timeout(CONNECT_TIMEOUT)
        .build()?;
    let searcher = Searcher::with_builder(web_builder(network, through)?)?;
    Ok((http, searcher))
}

/// Folderul `indexers/`, livrat lângă aplicație (`resources.rs`); la dezvoltare îl
/// citim din rădăcina proiectului.
pub fn indexers_folder() -> PathBuf {
    let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../indexers");
    crate::resources::resource_folder("indexers", dev)
}

/// Un fișier sau folder din datele aplicației (pe macOS, ~/Library/Application
/// Support/Noctura), lângă bibliotecă, dar nu în cache-ul torrentelor.
pub fn data_path(name: &str) -> PathBuf {
    let data = dirs::data_dir().unwrap_or_else(std::env::temp_dir);
    data.join("Noctura").join(name)
}
