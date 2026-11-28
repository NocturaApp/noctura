//! Ce trimite aplicația pe internet, în afară de torrente: căutarea în surse,
//! metadatele și miniaturile de pe Internet Archive. Totul merge pe un runtime
//! tokio mic, al aplicației, ca fereastra să nu aștepte niciodată rețeaua sau
//! discul. Răspunsurile se întorc pe canale `oneshot`, pe care GPUI le așteaptă în
//! `cx.spawn`, la fel ca la motorul de torrent (`noctura_movie.rs`). Cererile pleacă
//! pe același drum ca torentele (VPN, proxy sau direct), după `Network`; la un mod
//! nou, `Web` se pornește din nou (vezi `noctura_net.rs`).

use std::path::PathBuf;
use std::time::Duration;

use noctura_indexers::Searcher;
use noctura_torrent::{Network, route_http};
use tokio::runtime::Runtime;

/// Un nume generic, fără nimic despre utilizator sau sistemul lui, ca la căutare.
const USER_AGENT: &str = "Noctura/0.1";
/// Metadatele și miniaturile sunt mici; o cerere mai lungă de atât e o problemă.
const TIMEOUT: Duration = Duration::from_secs(20);

pub struct Web {
    pub runtime: Runtime,
    /// Pentru metadate și miniaturi; se clonează ieftin în fiecare task.
    pub http: reqwest::Client,
    pub searcher: Searcher,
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
}

fn build(network: &Network) -> anyhow::Result<Web> {
    // Două fire ajung: cererile așteaptă aproape tot timpul rețeaua.
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_name("noctura-web")
        .enable_all()
        .build()?;
    // Cu VPN, o cerere făcută cât interfața lipsește eșuează, nu pleacă direct.
    let http = route_http(reqwest::Client::builder(), network)?
        .user_agent(USER_AGENT)
        .timeout(TIMEOUT)
        .build()?;
    let searcher = Searcher::with_builder(route_http(reqwest::Client::builder(), network)?)?;
    Ok(Web {
        runtime,
        http,
        searcher,
    })
}

/// Folderul `indexers/`: în aplicația împachetată stă în `Contents/Resources`, ca
/// `assets/`; la dezvoltare îl citim din rădăcina proiectului.
pub fn indexers_folder() -> PathBuf {
    if let Ok(exe) = std::env::current_exe()
        && let Some(contents) = exe.parent().and_then(|macos| macos.parent())
    {
        let bundled = contents.join("Resources").join("indexers");
        if bundled.is_dir() {
            return bundled;
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../indexers")
}

/// Un fișier sau folder din datele aplicației (pe macOS, ~/Library/Application
/// Support/Noctura), lângă bibliotecă, dar nu în cache-ul torrentelor.
pub fn data_path(name: &str) -> PathBuf {
    let data = dirs::data_dir().unwrap_or_else(std::env::temp_dir);
    data.join("Noctura").join(name)
}
