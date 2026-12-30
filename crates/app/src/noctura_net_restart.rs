//! Cum pornesc din nou motorul de torrent și clientul web când se schimbă ceva:
//! alt mod de rețea, alt folder pentru filme, VPN-ul apărut sau revenit. Când se
//! face fiecare decide `noctura_net.rs`; aici e doar repornirea.

use gpui::Context;
use noctura_torrent::{Engine, Network};

use crate::cache_dir::resolve;
use crate::net_state::start_torrents;
use crate::noctura::Noctura;
use crate::web::Web;

impl Noctura {
    /// Mod nou: motor și client web noi; Acasă și Filme se caută din nou.
    pub(crate) fn apply_network(&mut self, network: Network, cx: &mut Context<Self>) {
        if let Some(old) = self.torrents.take() {
            old.stop();
        }
        if let Some(old) = self.web.take() {
            old.runtime.shutdown_background();
        }
        self.cache_dir = resolve(&self.prefs.cache_folder.text);
        self.torrents = start_torrents(&self.cache_dir.path, &network);
        self.web = Web::start(&network);
        self.network = network;
        self.clean_cache(cx);
        self.load_home(cx);
        // Filmele se cer o singură dată; cu modul vechi căutările poate n-au mers
        // (VPN-ul lipsea), așa că le cerem din nou la următoarea intrare pe Filme.
        self.movies.asked = false;
        if self.screen == crate::noctura::Screen::Movies {
            self.load_movies(cx);
        }
    }

    /// Folder nou: doar motorul pornește din nou; fișierele din folderul vechi rămân acolo.
    pub(crate) fn apply_folder(&mut self, cx: &mut Context<Self>) {
        if let Some(old) = self.torrents.take() {
            old.stop();
        }
        self.cache_dir = resolve(&self.prefs.cache_folder.text);
        eprintln!("noctura: folderul pentru filme: {:?}", self.cache_dir.path);
        self.torrents = start_torrents(&self.cache_dir.path, &self.network);
        self.clean_cache(cx);
        cx.notify();
    }

    /// VPN-ul lipsea la pornire; când apare, motorul pornește legat de el.
    pub(crate) fn try_vpn_again(&mut self, cx: &mut Context<Self>) {
        if let Ok(engine) = Engine::start(self.cache_dir.path.clone(), &self.network) {
            eprintln!("noctura: VPN-ul e conectat, torentele pot porni");
            self.torrents = Some(engine);
            self.clean_cache(cx);
        }
    }

    /// Doar după ce VPN-ul a revenit: cât lipsește, motorul rămâne oprit, pe pauză.
    pub(crate) fn restart_after_drop(&mut self, cx: &mut Context<Self>) {
        if let Some(old) = self.torrents.take() {
            old.stop();
        }
        eprintln!("noctura: VPN-ul a revenit, pornesc torentele din nou");
        self.torrents = start_torrents(&self.cache_dir.path, &self.network);
        self.clean_cache(cx);
    }
}
