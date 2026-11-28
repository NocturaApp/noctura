//! Semnalele de gust ca parte din `Swell`, chiar din locurile unde se întâmplă:
//! detaliile deschise (`swell_details.rs`), „Lista mea”, filmul pornit
//! (`swell_history.rs`), ieșirea din player cu cât s-a văzut (`swell_player.rs`)
//! și căutările (`swell_search.rs`). Fiecare se scrie pe disc imediat, pe
//! runtime-ul din `web.rs`, nu pe firul ferestrei.

use crate::catalog::Item;
use crate::swell::Swell;
use crate::taste::{now_secs, save_taste_in};
use crate::viewer_path::viewer_folder;

impl Swell {
    pub fn note_opened(&mut self, item: &Item) {
        self.taste.opened(&item.id, &item.name, now_secs());
        self.learn_film(item);
        self.save_taste_soon();
    }

    pub fn note_listed(&mut self, item: &Item, on: bool) {
        self.taste.listed(&item.id, &item.name, on, now_secs());
        self.learn_film(item);
        self.save_taste_soon();
    }

    pub fn note_played(&mut self, item: &Item) {
        self.taste.played(&item.id, &item.name, now_secs());
        self.learn_film(item);
        self.save_taste_soon();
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
