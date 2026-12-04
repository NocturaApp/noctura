//! Calitatea pe care o caută „Redă” și cu care se deschide lista de variante: cea
//! aleasă în Setări sau, la „Automată”, cea potrivită ecranului și discului.

use noctura_torrent::RESERVE;

use crate::layout::screen_height;
use crate::noctura::Noctura;
use crate::quality::auto_quality;

impl Noctura {
    pub fn preferred_quality(&self) -> u32 {
        match self.prefs.quality {
            0 => self.preferred_quality_auto(),
            chosen => chosen,
        }
    }

    /// Ce ar alege „Automată” acum; Setările o arată lângă pastile.
    pub fn preferred_quality_auto(&self) -> u32 {
        auto_quality(screen_height(), self.free_disk(), self.prefs.goal)
    }

    /// Cât poate ocupa un film nou: liberul de pe disc minus rezerva motorului.
    pub fn room_for_movie(&self) -> Option<u64> {
        self.free_disk().map(|free| free.saturating_sub(RESERVE))
    }

    fn free_disk(&self) -> Option<u64> {
        self.cache_usage.as_ref()?.free
    }
}
