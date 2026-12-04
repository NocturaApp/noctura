//! Cât din bufferul de pornire e deja pe disc, pentru procentul din mijlocul
//! playerului. Fără el, ecranul stătea câteva secunde doar cu imaginea titlului
//! și unii credeau că filmul nu merge. Cât ține cursa scrie aici partea celui
//! mai avansat candidat; după ce filmul e ales, o citim direct din torrentul lui.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::add::Opened;
use crate::add_prepare::have;
use crate::engine::Engine;
use crate::race_end::Lap;
use crate::race_runner::start_need;

/// Partea adusă, în miimi: un număr simplu, pe care cursa îl scrie de pe firul
/// ei și fereastra îl citește la fiecare cadru, fără lacăt.
pub type Starting = Arc<AtomicU32>;

impl Engine {
    /// Cât a adus cel mai bun candidat al cursei, între 0 și 1.
    pub fn race_share(&self) -> f32 {
        self.shared.starting.load(Ordering::Relaxed) as f32 / 1000.
    }

    /// Cât din bufferul de pornire are filmul deschis, între 0 și 1. Un film
    /// care e deja tot în cache e gata de la început.
    pub fn start_share(&self, opened: &Opened) -> f32 {
        let Some(torrent) = self.shared.find(&opened.info_hash) else {
            return 0.;
        };
        let bytes = have(&torrent, opened.file_index);
        if bytes >= opened.len {
            return 1.;
        }
        (bytes as f32 / start_need(opened.len) as f32).min(1.)
    }
}

/// Partea celui mai avansat candidat, de scris în `Shared::starting`.
pub fn best_share(laps: &[Lap]) -> u32 {
    let mut best = 0.;
    for lap in laps {
        let share = match lap.ready {
            true => 1.,
            false => lap.gained as f32 / start_need(lap.len) as f32,
        };
        if share > best {
            best = share;
        }
    }
    (best.min(1.) * 1000.) as u32
}
