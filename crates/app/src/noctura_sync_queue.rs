//! Schimbările de aici puse la coadă pentru celelalte dispozitive, chiar din
//! locurile unde se întâmplă: ieșirea din player, „Lista mea”, semnalele de gust.
//! Cât profilul nu e legat, nu se pune nimic. La legare se pune tot ce știe
//! profilul, ca un dispozitiv nou să primească tot istoricul.

use std::time::{SystemTime, UNIX_EPOCH};

use crate::catalog::Item;
use crate::my_list_form::from_item;
use crate::noctura::Noctura;
use crate::sync_body::{list_item, note_item, progress_item, start_item};
use crate::sync_state::{SyncItem, save_sync};
use crate::viewer_path::viewer_folder;

/// Ce era deja în listă la legare n-are oră: orice schimbare reală trece înaintea lui.
const LONG_AGO: i64 = 1;

impl Noctura {
    fn queue_sync(&mut self, item: SyncItem) {
        if !self.sync.state.linked() {
            return;
        }
        self.sync.state.queue(item);
        save_sync(&viewer_folder(), &self.sync.state);
    }

    /// Unde a rămas filmul din player, după ce s-a salvat.
    pub fn queue_progress(&mut self) {
        let (Some(library), Some(player)) = (&self.library, &self.player) else {
            return;
        };
        let Some(file_id) = player.file_id else {
            return;
        };
        if let Ok(Some(synced)) = library.synced_file(file_id) {
            self.queue_sync(progress_item(&synced));
        }
    }

    pub fn queue_list(&mut self, item: &Item, on: bool) {
        let saved = on
            .then(|| serde_json::to_value(from_item(item)).ok())
            .flatten();
        self.queue_sync(list_item(&item.id, saved, now_ms()));
    }

    pub fn queue_note(&mut self, id: &str) {
        let Some(note) = self.taste.note_of(id) else {
            return;
        };
        let item = note_item(note, self.taste.facts.get(id), now_ms());
        self.queue_sync(item);
    }

    pub fn queue_start(&mut self) {
        let item = start_item(&self.taste.genres, &self.taste.eras, now_ms());
        self.queue_sync(item);
    }

    /// La legare: tot istoricul, toată lista și toate gusturile, cu orele lor.
    pub fn queue_everything(&mut self) {
        let mut items = Vec::new();
        if let Some(library) = &self.library {
            for synced in library.all_synced().unwrap_or_default() {
                items.push(progress_item(&synced));
            }
        }
        for item in &self.my_list {
            let saved = serde_json::to_value(from_item(item)).ok();
            items.push(list_item(&item.id, saved, LONG_AGO));
        }
        for note in &self.taste.films {
            let at = note.last as i64 * 1000;
            items.push(note_item(note, self.taste.facts.get(&note.id), at));
        }
        if !self.taste.genres.is_empty() || !self.taste.eras.is_empty() {
            items.push(start_item(&self.taste.genres, &self.taste.eras, LONG_AGO));
        }
        for item in items {
            self.sync.state.queue(item);
        }
        save_sync(&viewer_folder(), &self.sync.state);
    }
}

/// În milisecunde, ca „pus” și „scos” în aceeași secundă să rămână în ordine.
pub fn now_ms() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(time) => time.as_millis() as i64,
        Err(_) => 0,
    }
}
