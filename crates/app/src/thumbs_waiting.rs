//! Pozele cerute care încă n-au ajuns pe disc. Cât o poză e pe drum, cardul ei
//! pulsează (`skeleton.rs`); una care n-a putut fi adusă iese de aici, ca un card
//! fără poză să nu pulseze la nesfârșit.

use std::collections::HashSet;
use std::sync::{LazyLock, Mutex};

/// Global, ca `thumbs::READY`: îl scriu firele tokio și îl citește fiecare card.
static WAITING: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(|| Mutex::new(HashSet::new()));

pub fn wait_for(key: &str) {
    if let Ok(mut waiting) = WAITING.lock() {
        waiting.insert(key.to_string());
    }
}

/// Poza a venit sau n-a mai venit; oricum, nu mai așteptăm.
pub fn done_waiting(key: &str) {
    if let Ok(mut waiting) = WAITING.lock() {
        waiting.remove(key);
    }
}

pub fn is_waiting(key: &str) -> bool {
    match WAITING.lock() {
        Ok(waiting) => waiting.contains(key),
        Err(_) => false,
    }
}
