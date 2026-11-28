//! Subtitrările din player: fișierele sosite de la add-on-uri (`subs_fetch.rs`)
//! așteaptă până mpv a deschis filmul, apoi devin piste. Tasta S și butonul trec
//! prin ele: oprite, prima limbă (a aplicației, dacă există), a doua… și iar oprite.

use std::time::Instant;

use crate::player::PlayerState;
use crate::subs_state::next_shown;

impl PlayerState {
    /// Dacă filmul e deschis și au venit subtitrări, le adaugă (vezi `swell_subs_wait.rs`).
    /// Prima e în limba aplicației (vezi `subs_pick.rs`), deci pe ea o arătăm.
    pub fn attach_subtitles(&mut self) {
        if self.subs.waiting.is_empty() || self.duration() <= 0. {
            return;
        }
        let Some(video) = &self.video else {
            return;
        };
        for file in std::mem::take(&mut self.subs.waiting) {
            if let Some(sid) = video.add_subtitle(&file.path, &file.label) {
                self.subs.tracks.push((file.label, sid));
            }
        }
        self.subs.shown = self.subs.first_shown();
        eprintln!(
            "swell: {} subtitrări în player, se vede: {}",
            self.subs.tracks.len(),
            self.subs.hud_text()
        );
        video.show_subtitle(self.subs.sid());
    }

    /// Tasta S și butonul: următoarea limbă, apoi oprite.
    pub fn cycle_subtitles(&mut self) {
        self.subs.shown = next_shown(self.subs.shown, self.subs.tracks.len());
        if let Some(video) = &self.video {
            video.show_subtitle(self.subs.sid());
        }
        self.subs.hud_at = Some(Instant::now());
    }
}
