//! Toate titlurile pe care le știe aplicația acum, ca `Film`. Ordinea contează:
//! cele de la început sunt cele mai populare (`rank.rs` le dă un mic avans).
//! Un titlu apare o dată; ce știe în plus o altă listă despre el se adaugă.

use std::collections::HashMap;

use crate::film::Film;

#[derive(Default)]
pub struct Pool {
    pub films: Vec<Film>,
    index: HashMap<String, usize>,
}

impl Pool {
    pub fn get(&self, id: &str) -> Option<&Film> {
        self.films.get(*self.index.get(id)?)
    }

    pub fn add(&mut self, film: Film) {
        match self.index.get(&film.id) {
            Some(&index) => self.films[index].fill(&film),
            None => {
                self.index.insert(film.id.clone(), self.films.len());
                self.films.push(film);
            }
        }
    }
}
