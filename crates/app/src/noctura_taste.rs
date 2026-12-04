//! Semnalele de gust ca parte din `Noctura`, chiar din locurile unde se întâmplă:
//! detaliile deschise (`noctura_details.rs`), „Lista mea”, filmul pornit
//! (`noctura_history.rs`), ieșirea din player cu cât s-a văzut (`noctura_player.rs`)
//! și căutările (`noctura_search.rs`). Fiecare se scrie pe disc imediat, pe
//! runtime-ul din `web.rs`, nu pe firul ferestrei, și se pune la coada de
//! sincronizare (`noctura_sync_queue.rs`). Căutările nu pleacă de pe dispozitiv.

use crate::catalog::Item;
use crate::noctura::Noctura;
use crate::taste::{now_secs, save_taste_in};
use crate::viewer_path::viewer_folder;

impl Noctura {
    pub fn note_opened(&mut self, item: &Item) {
        self.taste.opened(&item.id, &item.name, now_secs());
        self.learn_film(item);
        self.save_taste_soon();
        self.queue_note(&item.id);
    }

    pub fn note_listed(&mut self, item: &Item, on: bool) {
        self.taste.listed(&item.id, &item.name, on, now_secs());
        self.learn_film(item);
        self.save_taste_soon();
        self.queue_note(&item.id);
    }

    pub fn note_played(&mut self, item: &Item) {
        self.taste.played(&item.id, &item.name, now_secs());
        self.learn_film(item);
        self.save_taste_soon();
        self.queue_note(&item.id);
    }

    /// La ieșirea din player: cât s-a văzut din film. Lăsat după câteva minute
    /// înseamnă altceva decât văzut până la capăt (`profile.rs`).
    pub fn note_watched(&mut self) {
        let Some(player) = &self.player else {
            return;
        };
        let id = player.item.id.to_string();
        let (position, duration) = (player.position(), player.duration());
        self.taste.watched(&id, position, duration);
        self.save_taste_soon();
        self.queue_note(&id);
    }

    pub fn note_search(&mut self, text: &str) {
        self.taste.searched(text, now_secs());
        self.save_taste_soon();
    }

    /// Fără runtime (la închiderea aplicației, de pildă) se scrie pe loc.
    pub fn save_taste_soon(&self) {
        let taste = self.taste.clone();
        let folder = viewer_folder();
        match &self.web {
            Some(web) => {
                web.runtime
                    .spawn(async move { save_taste_in(&folder, &taste) });
            }
            None => save_taste_in(&folder, &taste),
        }
    }
}
