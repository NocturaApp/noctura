//! Semnalele care nu vin dintr-un titlu ales: ce a căutat omul, ce i s-a arătat
//! pe Acasă (de multe ori și neatins înseamnă „nu mă interesează”), trăsăturile
//! titlurilor atinse și mutarea din forma veche a fișierului. Despărțite de
//! `taste_events.rs`, ca fiecare fișier să rămână scurt.

use crate::film::Film;
use crate::taste::{Note, Searched, Taste};
use crate::taste_events::FILMS_MOST;

const SEARCHES_MOST: usize = 30;
/// Literele tastate una după alta („spi”, „spid”…) sunt aceeași căutare.
const SAME_SEARCH_S: u64 = 90;

impl Taste {
    pub fn searched(&mut self, text: &str, now: u64) {
        let text = text.trim().to_lowercase();
        if text.chars().count() < 3 {
            return;
        }
        if let Some(last) = self.searches.first()
            && now.saturating_sub(last.at) < SAME_SEARCH_S
            && (text.starts_with(&last.text) || last.text.starts_with(&text))
        {
            self.searches.remove(0);
        }
        self.searches.insert(0, Searched { text, at: now });
        self.searches.truncate(SEARCHES_MOST);
    }

    /// Titlul a stat sus pe Acasă; `true` doar prima oară la pornirea asta.
    pub fn shown(&mut self, id: &str, title: &str, now: u64) -> bool {
        if !self.shown_now.insert(id.to_string()) {
            return false;
        }
        match self.films.iter_mut().find(|note| note.id == id) {
            Some(note) => note.shown += 1,
            None => self.films.push(Note {
                id: id.to_string(),
                title: title.to_string(),
                last: now,
                shown: 1,
                ..Note::default()
            }),
        }
        self.films.truncate(FILMS_MOST);
        true
    }

    /// Trăsăturile unui titlu atins; ce se știe deja rămâne unde lipsește noul.
    pub fn learn(&mut self, mut film: Film) {
        if let Some(known) = self.facts.get(&film.id) {
            film.fill(known);
        }
        self.facts.insert(film.id.clone(), film);
    }

    /// Din forma veche (`seen`): fiecare film pornit devine o notă, câte o zi mai veche.
    pub fn move_old_seen(&mut self, now: u64) {
        let old = std::mem::take(&mut self.seen);
        for (index, id) in old.iter().enumerate().rev() {
            let note = self.touch(id, "", now.saturating_sub(index as u64 * 86_400));
            note.plays = note.plays.max(1);
        }
    }
}
