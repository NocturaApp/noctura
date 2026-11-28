//! Partea motorului care ține de cache și seed, pentru aplicație: alegerile
//! utilizatorului, „playerul s-a închis”, curățenia și cât ocupă cache-ul.
//! Toate pornesc un task pe runtime-ul motorului și se întorc imediat.

use futures::channel::oneshot;

use crate::cache_pick::Policy;
use crate::cache_scan::disk_bytes;
use crate::clean::{clean, clear};
use crate::engine::Engine;
use crate::seed::release;
use crate::space::free_bytes;

/// Cât ocupă cache-ul și cât e liber pe discul lui, în octeți.
pub struct Usage {
    pub used: u64,
    /// `None` dacă sistemul nu spune cât e liber.
    pub free: Option<u64>,
}

impl Engine {
    /// Alegerile din Setări; se aplică de la următoarea curățenie sau următorul seed.
    pub fn set_policy(&self, policy: Policy) {
        let mut current = self
            .shared
            .policy
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *current = policy;
    }

    /// Playerul s-a închis: torrentul se pune pe pauză sau, dacă e terminat, mai
    /// trimite altora o vreme (vezi `seed.rs`); apoi se face curățenia cache-ului.
    pub fn release(&self, info_hash: &str) {
        let shared = self.shared.clone();
        let info_hash = info_hash.to_string();
        self.runtime.spawn(release(shared, info_hash));
    }

    /// Curățenia cache-ului după alegerile de acum, de exemplu la pornire.
    pub fn clean(&self) {
        let shared = self.shared.clone();
        self.runtime.spawn(async move { clean(&shared).await });
    }

    /// „Golește cache-ul” din Setări: șterge tot, în afară de intrările marcate
    /// „Păstrează” și de torentele în folosință. Răspunsul vine după ștergere.
    pub fn clear(&self) -> oneshot::Receiver<()> {
        let (answer, receiver) = oneshot::channel();
        let shared = self.shared.clone();
        self.runtime.spawn(async move {
            clear(&shared).await;
            let _ = answer.send(());
        });
        receiver
    }

    /// Cât ocupă cache-ul; parcurgerea folderului merge pe un fir de fundal.
    pub fn usage(&self) -> oneshot::Receiver<Usage> {
        let (answer, receiver) = oneshot::channel();
        let folder = self.shared.folder.clone();
        self.runtime.spawn_blocking(move || {
            let usage = Usage {
                used: disk_bytes(&folder),
                free: free_bytes(&folder),
            };
            let _ = answer.send(usage);
        });
        receiver
    }
}
