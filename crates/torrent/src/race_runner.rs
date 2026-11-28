//! Un candidat pornit în cursă (`race.rs`): cât avea din film la pornire, cât a
//! adus de atunci și cât de repede. Câștigătorul se alege în `race_end.rs`.

use std::time::Instant;

use crate::add::Opened;
use crate::add_prepare::have;
use crate::race::Measured;
use crate::race_end::Lap;
use crate::shared::Shared;
use crate::stats::read;
use crate::warm::TAIL;

/// Cât trebuie să aducă un candidat cel puțin ca filmul să poată porni fără pauze.
pub const BUFFER: u64 = 4 * 1024 * 1024;
/// Partea din fișier care trebuie adusă înainte de pornire: o miime, cam 8–10
/// secunde de film la orice mărime. Un fișier de 25 GB trebuie deci să aducă
/// 25 MB, nu 4: altfel câștigă cursa și apoi se oprește mereu să încarce.
const START_SHARE: u64 = 1000;

pub struct Runner {
    pub index: usize,
    pub opened: Opened,
    /// Octeții din film care erau deja pe disc când a pornit (din cache).
    start_bytes: u64,
    started: Instant,
}

impl Runner {
    pub fn new(shared: &Shared, index: usize, opened: Opened) -> Runner {
        let start_bytes = bytes(shared, &opened);
        Runner {
            index,
            opened,
            start_bytes,
            started: Instant::now(),
        }
    }

    fn gained(&self, shared: &Shared) -> u64 {
        bytes(shared, &self.opened).saturating_sub(self.start_bytes)
    }

    /// Cum stă acum. E gata de pornit dacă a adus bufferul sau avea deja tot filmul.
    pub fn lap(&self, shared: &Shared) -> Lap {
        let gained = self.gained(shared);
        let whole = bytes(shared, &self.opened) >= self.opened.len;
        Lap {
            index: self.index,
            gained,
            len: self.opened.len,
            ready: whole || gained >= start_need(self.opened.len),
        }
    }

    pub fn measure(&self, shared: &Shared) -> Measured {
        let seconds = self.started.elapsed().as_secs_f64().max(0.1);
        let peers = match shared.find(&self.opened.info_hash) {
            Some(torrent) => read(&torrent, self.opened.file_index).peers,
            None => 0,
        };
        Measured {
            index: self.index,
            info_hash: self.opened.info_hash.clone(),
            bytes_per_s: self.gained(shared) as f64 / seconds,
            peers,
        }
    }
}

/// Câți octeți trebuie aduși înainte de pornire, pentru un fișier de `len` octeți.
/// Coada fișierului se cere și ea din timp (`warm.rs`) și intră în ce a adus
/// candidatul, deci o adunăm: altfel ar fi „gata” doar cu coada, fără început.
pub fn start_need(len: u64) -> u64 {
    (len / START_SHARE).max(BUFFER) + TAIL
}

fn bytes(shared: &Shared, opened: &Opened) -> u64 {
    match shared.find(&opened.info_hash) {
        Some(torrent) => have(&torrent, opened.file_index),
        None => 0,
    }
}
