//! Semnalele despre un titlu care intră în `Taste`, câte o funcție pentru fiecare:
//! detalii deschise, „Lista mea”, pornit, cât s-a văzut. Celelalte (căutări, ce
//! s-a arătat pe Acasă) sunt în `taste_signals.rs`. Funcții fără ceas și fără disc
//! (`now` vine din afară), ca să se poată testa.

use crate::taste::{Note, Taste};

/// Gustul se schimbă: titlurile atinse acum câteva sute nu mai spun mare lucru.
pub const FILMS_MOST: usize = 400;

impl Taste {
    pub fn note_of(&self, id: &str) -> Option<&Note> {
        self.films.iter().find(|note| note.id == id)
    }

    /// Nota titlului, mutată în față; un titlu nou primește una goală.
    pub fn touch(&mut self, id: &str, title: &str, now: u64) -> &mut Note {
        let mut note = match self.films.iter().position(|note| note.id == id) {
            Some(index) => self.films.remove(index),
            None => Note {
                id: id.to_string(),
                ..Note::default()
            },
        };
        note.title = title.to_string();
        note.last = now;
        self.films.insert(0, note);
        self.films.truncate(FILMS_MOST);
        &mut self.films[0]
    }

    pub fn opened(&mut self, id: &str, title: &str, now: u64) {
        self.touch(id, title, now).opened += 1;
    }

    pub fn listed(&mut self, id: &str, title: &str, on: bool, now: u64) {
        let note = self.touch(id, title, now);
        note.unlisted = note.listed && !on;
        note.listed = on;
    }

    pub fn played(&mut self, id: &str, title: &str, now: u64) {
        self.touch(id, title, now).plays += 1;
    }

    pub fn liked(&mut self, id: &str, title: &str, on: bool, now: u64) {
        let note = self.touch(id, title, now);
        note.liked = on;
        // Ales ca preferat: un 👎 de mai demult nu mai e valabil.
        if on {
            note.disliked = false;
        }
    }

    /// La ieșirea din player: până unde a ajuns, din toată durata.
    pub fn watched(&mut self, id: &str, position: f64, duration: f64) {
        let Some(note) = self.films.iter_mut().find(|note| note.id == id) else {
            return;
        };
        if duration > 0. && position > 0. {
            note.reached = note.reached.max(position / duration);
            note.seconds = note.seconds.max(position);
        }
    }
}
