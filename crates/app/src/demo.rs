//! Ce a rămas fix pe Acasă: titlul din imaginea mare, ales de noi (Sintel, cu
//! anul, durata și descrierea aduse de la archive.org în `swell_meta.rs`), și
//! descărcările din meniu, încă date de demonstrație. Rândurile vin din
//! `indexers/home/rows.json`, iar „Continuă vizionarea” din istoric.

use crate::catalog::{Download, Featured};
use crate::demo_torrents::item;

/// Identificatorul titlului din imaginea mare.
const FEATURED: &str = "Sintel";

pub fn featured() -> Featured {
    Featured {
        item: item(FEATURED, "Sintel"),
        kicker: "FILM · BLENDER STUDIO",
        // Vin de la archive.org (`Swell::fetch_meta`) și din istoric (`refresh_shelves`).
        meta: None,
        watched: None,
    }
}

pub fn downloads() -> Vec<Download> {
    vec![
        Download {
            name: "Night of the Living Dead",
            art: "notld",
            progress: 0.62,
            detail: "62% · 4,2 MB/s · 3 min rămase",
        },
        Download {
            name: "Flash Gordon · Cap. 5",
            art: "flash5",
            progress: 0.18,
            detail: "18% · 1,6 MB/s · 9 min rămase",
        },
    ]
}
