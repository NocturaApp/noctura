//! Ce pleacă din cache (PLAN.md, secțiunea 6), ales doar din listă, fără să
//! atingă discul, ca regula să poată fi verificată în teste:
//! - „Șterge după vizionare”: pleacă tot ce nu e în folosință;
//! - „Limită de spațiu”: pleacă întâi ce n-a mai fost deschis de cel mai mult
//!   timp, până ce cache-ul intră sub limită;
//! - „Păstrează tot”: nu pleacă nimic.
//!
//! Ce rulează acum, ce încă trimite altora și ce e marcat „Păstrează” nu pleacă niciodată.

use std::time::Duration;

use crate::cache_scan::Entry;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CacheMode {
    AfterWatch,
    /// Limita aleasă, în octeți.
    Limit(u64),
    KeepAll,
}

/// Alegerile utilizatorului pe care motorul le aplică singur.
#[derive(Clone, Debug)]
pub struct Policy {
    pub cache: CacheMode,
    /// Intrările din cache marcate „Păstrează”, după nume (de exemplu `Sintel`).
    pub keep: Vec<String>,
    /// Cât trimite altora un film terminat (PLAN.md, secțiunea 7); `None` = deloc.
    pub seed_for: Option<Duration>,
}

impl Default for Policy {
    /// Valorile implicite din PLAN.md: limită de 20 GB, seed cel mult o oră.
    fn default() -> Self {
        Policy {
            cache: CacheMode::Limit(20 * GB),
            keep: Vec::new(),
            seed_for: Some(Duration::from_secs(60 * 60)),
        }
    }
}

pub const GB: u64 = 1024 * 1024 * 1024;

/// Limita nu poate depăși 90% din spațiul pe care l-ar avea cache-ul: ce ocupă
/// acum plus ce e liber pe disc. Fără cache-ul de acum în socoteală, limita ar
/// scădea cu fiecare film descărcat și ar șterge tot mai mult.
pub fn real_limit(limit: u64, used: u64, free: u64) -> u64 {
    let room = used.saturating_add(free);
    limit.min(room / 10 * 9)
}

/// Numele intrărilor de șters, cele mai vechi primele. `free` e spațiul liber pe disc.
pub fn pick(mut entries: Vec<Entry>, mode: CacheMode, free: u64, safe: &[String]) -> Vec<String> {
    let mut used = 0;
    for entry in &entries {
        used += entry.bytes;
    }
    let limit = match mode {
        CacheMode::AfterWatch => 0,
        CacheMode::Limit(limit) => real_limit(limit, used, free),
        CacheMode::KeepAll => return Vec::new(),
    };
    entries.sort_by_key(|entry| entry.opened);
    let mut doomed = Vec::new();
    for entry in entries {
        // Fără limită pleacă și folderele goale, rămase de la filme abia începute.
        if used <= limit && mode != CacheMode::AfterWatch {
            break;
        }
        if safe.contains(&entry.name) {
            continue;
        }
        used -= entry.bytes;
        doomed.push(entry.name);
    }
    doomed
}

#[cfg(test)]
#[path = "cache_pick_tests.rs"]
mod tests;
