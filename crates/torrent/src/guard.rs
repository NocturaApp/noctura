//! Starea protecției, pe care o scrie verificarea de la câteva secunde (`watch.rs`)
//! și o citesc motorul, serverul local și aplicația. E un singur număr atomic,
//! pentru că îl citește și firul ferestrei, care nu trebuie să aștepte un lacăt.

use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Protection {
    /// Mod direct: nimic de protejat, adresa reală se vede.
    Direct,
    /// Interfața VPN are adresă, sau proxy-ul răspunde.
    Protected,
    /// Interfața VPN a dispărut sau proxy-ul nu răspunde.
    Down,
    /// Interfața VPN a revenit după o cădere. librqbit ține minte numărul vechi al
    /// interfeței, deci sesiunea trebuie pornită din nou înainte de orice torrent.
    NeedsRestart,
}

/// Starea, plus dacă ea oprește torentele: doar cu interfață VPN și kill switch.
/// Cu proxy nu e nevoie, pentru că librqbit nu ocolește un proxy căzut.
#[derive(Clone)]
pub struct Guard {
    state: Arc<AtomicU8>,
    enforce: bool,
}

impl Guard {
    pub fn new(start: Protection, enforce: bool) -> Guard {
        let guard = Guard {
            state: Arc::new(AtomicU8::new(0)),
            enforce,
        };
        guard.set(start);
        guard
    }

    pub fn get(&self) -> Protection {
        match self.state.load(Ordering::Relaxed) {
            1 => Protection::Protected,
            2 => Protection::Down,
            3 => Protection::NeedsRestart,
            _ => Protection::Direct,
        }
    }

    pub fn set(&self, protection: Protection) {
        self.state.store(protection as u8, Ordering::Relaxed);
    }

    /// Kill switch-ul e pornit și VPN-ul nu e (sigur) acolo: niciun torrent nu merge.
    pub fn blocked(&self) -> bool {
        let unsafe_now = matches!(self.get(), Protection::Down | Protection::NeedsRestart);
        self.enforce && unsafe_now
    }
}

/// „VPN-ul nu e conectat, torentele sunt oprite.” Un tip separat, ca la `NoSpace`,
/// ca aplicația s-o poată recunoaște și explica (vezi `Unprotected::is`).
#[derive(Debug)]
pub struct Unprotected;

impl fmt::Display for Unprotected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "VPN-ul nu e conectat, deci torentele sunt oprite")
    }
}

impl std::error::Error for Unprotected {}

impl Unprotected {
    pub fn is(error: &anyhow::Error) -> bool {
        error.downcast_ref::<Unprotected>().is_some()
    }
}
