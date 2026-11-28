//! Oprirea unei descărcări de mână, din meniul de descărcări, și curățenia după
//! ce s-a închis playerul. Un film care nu se mai vede nu are de ce să descarce
//! mai departe: dacă un torrent a rămas pornit (de exemplu, o sursă din cursa de
//! la pornire care n-a mai fost eliberată), îl punem pe pauză, cu tot ce s-a
//! descărcat păstrat pe disc.

use crate::clean::clean;
use crate::engine::Engine;
use crate::seed::pause;

impl Engine {
    /// Oprește torrentul oricum ar rula: din player, în seed sau pregătit dinainte.
    /// Aplicația arată butonul doar când torrentul nu e în playerul deschis.
    pub fn stop_download(&self, info_hash: &str) {
        let shared = self.shared.clone();
        let info_hash = info_hash.to_string();
        self.runtime.spawn(async move {
            // Fără loc în listă, o buclă de seed vede că nu mai e a ei și se oprește.
            shared.uses().forget(&info_hash);
            if let Some(torrent) = shared.find(&info_hash) {
                pause(&shared, &torrent, &info_hash).await;
            }
            shared.update_upload_limit();
            clean(&shared).await;
        });
    }

    /// Fără player deschis: tot ce mai descarcă, în afară de seed-uri, trece pe
    /// pauză. Aplicația o cere la câteva secunde după ieșirea din player, ca
    /// eliberarea obișnuită (`seed.rs`) să apuce să pornească seed-urile.
    pub fn stop_strays(&self) {
        let shared = self.shared.clone();
        self.runtime.spawn(async move {
            for torrent in shared.torrents() {
                let info_hash = torrent.info_hash().as_string();
                if torrent.is_paused() || shared.uses().is_seeding(&info_hash) {
                    continue;
                }
                eprintln!("noctura-torrent: {info_hash} descărca fără player, îl opresc");
                shared.uses().forget(&info_hash);
                pause(&shared, &torrent, &info_hash).await;
            }
            shared.update_upload_limit();
            clean(&shared).await;
        });
    }
}
