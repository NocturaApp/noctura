//! Id-ul unui profil pe server: 16 cifre hex, alese la întâmplare, ca profilurile
//! făcute pe dispozitive diferite să nu se încurce. Profilurile de dinainte îl
//! primesc la prima pornire cu versiunea aceasta (`viewers_disk::load`).

use crate::viewer::Viewers;

pub fn new_uid() -> String {
    let mut bytes = [0u8; 8];
    if getrandom::fill(&mut bytes).is_err() {
        // Fără generatorul sistemului: ora, în nanosecunde, e tot unică pe dispozitiv.
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|time| time.as_nanos())
            .unwrap_or_default();
        bytes = (nanos as u64).to_le_bytes();
    }
    let mut uid = String::new();
    for byte in bytes {
        uid.push_str(&format!("{byte:02x}"));
    }
    uid
}

/// Dă un id profilurilor care n-au; `true` dacă a fost nevoie (de salvat).
pub fn fill_uids(viewers: &mut Viewers) -> bool {
    let mut filled = false;
    for viewer in &mut viewers.list {
        if viewer.uid.is_empty() {
            viewer.uid = new_uid();
            filled = true;
        }
    }
    filled
}
