//! Un candidat pornit în cursă (`race.rs`): cât avea din film la pornire, cât a
//! adus de atunci și cât de repede. Câștigătorul se alege în `race_end.rs`.

use std::time::Instant;

use crate::add::Opened;
use crate::add_prepare::have;
use crate::race::Measured;
use crate::race_end::Lap;
use crate::shared::Shared;
use crate::stats::read;

/// Cât trebuie să aducă un candidat ca filmul să poată porni fără pauze la început.
pub const BUFFER: u64 = 4 * 1024 * 1024;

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
            ready: whole || gained >= BUFFER,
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

fn bytes(shared: &Shared, opened: &Opened) -> u64 {
    match shared.find(&opened.info_hash) {
        Some(torrent) => have(&torrent, opened.file_index),
        None => 0,
    }
}
