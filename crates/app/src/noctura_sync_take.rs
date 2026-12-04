//! Ce a venit de pe celelalte dispozitive, pus la locul lui: „Lista mea” și
//! gusturile (`sync_take.rs`), apoi unde ai rămas, direct în bibliotecă. O
//! schimbare de aici încă netrimisă și mai nouă rămâne, nu e călcată.

use crate::my_list_disk;
use crate::noctura::Noctura;
use crate::sync_body::synced_of;
use crate::sync_state::SyncItem;
use crate::sync_take::{take_list, take_taste};

impl Noctura {
    /// Ce a venit de pe celelalte dispozitive, mai puțin ce avem aici mai nou, netrimis.
    pub fn take_synced(&mut self, items: &[SyncItem]) {
        let (mut list, mut taste, mut progress) = (false, false, false);
        for item in items {
            if self.sync.state.has_newer(item) {
                continue;
            }
            match item.kind.as_str() {
                "list" => list |= take_list(&mut self.my_list, item),
                "taste" => taste |= take_taste(&mut self.taste, item),
                "progress" => progress |= self.take_progress(item),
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
