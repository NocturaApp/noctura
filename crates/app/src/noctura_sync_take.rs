//! Ce a venit de pe celelalte dispozitive, pus la locul lui. Profilurile merg la
//! `noctura_sync_profiles.rs`; ce e al profilului de acum se pune acum („Lista
//! mea” și gusturile prin `sync_take.rs`, unde ai rămas direct în bibliotecă);
//! ce e al altui profil așteaptă până intră cineva în el. O schimbare de aici
//! încă netrimisă și mai nouă rămâne, nu e călcată.

use gpui::Context;

use crate::my_list_disk;
use crate::noctura::Noctura;
use crate::sync_body::synced_of;
use crate::sync_state::{SyncItem, local_key, owner};
use crate::sync_take::{take_list, take_taste};

impl Noctura {
    pub fn take_synced(&mut self, items: &[SyncItem], cx: &mut Context<Self>) {
        let uid = self.viewers.all.now().uid.clone();
        let (mut profiles, mut own) = (Vec::new(), Vec::new());
        for item in items {
            if self.sync.state.has_newer(item) {
                continue;
            }
            if item.kind == "profile" {
                profiles.push(item.clone());
                continue;
            }
            match owner(&item.key) {
                Some(owner) if owner == uid => own.push(item.clone()),
                Some(_) => self.sync.state.keep_for_later(item.clone()),
                // Fără profil în cheie: de la o versiune veche, nu știm al cui e.
                None => {}
            }
        }
        self.take_own(&own);
        self.take_profiles(&profiles, cx);
    }

    /// Schimbările profilului de acum, cu cheile încă `uid/cheie`.
    pub fn take_own(&mut self, items: &[SyncItem]) {
        let (mut list, mut taste, mut progress) = (false, false, false);
        for item in items {
            let mut item = item.clone();
            item.key = local_key(&item.key).to_string();
            match item.kind.as_str() {
                "list" => list |= take_list(&mut self.my_list, &item),
                "taste" => taste |= take_taste(&mut self.taste, &item),
                "progress" => progress |= self.take_progress(&item),
                _ => {}
            }
        }
        if list {
            my_list_disk::save(&self.my_list);
        }
        if taste {
            self.save_taste_soon();
        }
        if progress {
            self.refresh_shelves();
        }
    }

    fn take_progress(&self, item: &SyncItem) -> bool {
        let (Some(library), Some(synced)) = (&self.library, synced_of(item)) else {
            return false;
        };
        match library.apply_synced(&synced) {
            Ok(taken) => taken,
            Err(error) => {
                eprintln!("noctura: nu pot pune poziția venită de pe alt dispozitiv: {error:#}");
                false
            }
        }
    }
}
