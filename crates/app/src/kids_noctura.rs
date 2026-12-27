//! Filtrul „Copii” (`kids.rs`) ca parte din `Noctura`: la fiecare refacere a
//! rândurilor (`noctura_shelves.rs`) aflăm ce titluri sunt potrivite și scoatem
//! restul din Acasă, din grilele Filme și Seriale și din filtrele de gen.
//! Pentru celelalte profiluri nu schimbă nimic.

use crate::catalog::Card;
use crate::home_order::Row;
use crate::kids::{BANNED, film_ok, kids_cards, kids_ids, kids_rows};
use crate::movie_genres::GenreDef;
use crate::noctura::Noctura;

impl Noctura {
    /// Lista de titluri potrivite doar crește cât stă deschis profilul; o
    /// golește schimbarea profilului (`who_switch.rs`).
    pub fn kids_learn(&mut self) {
        if self.kids() {
            let found = kids_ids(&self.movies.discover, &self.taste.facts);
            self.viewers.allowed.extend(found);
            for film in self.movies.season.iter().flat_map(|found| &found.films) {
                if film_ok(film) {
                    self.viewers.allowed.insert(film.id.clone());
                }
            }
        }
    }

    pub fn kids_only(&self, cards: &mut Vec<Card>) {
        if self.kids() {
            kids_cards(cards, &self.viewers.allowed);
        }
    }

    pub fn kids_home(&self, rows: &mut Vec<Row>) {
        if self.kids() {
            kids_rows(rows, &self.viewers.allowed);
        }
    }

    /// Ordinea grilelor Filme și Seriale (`grid_mix.rs`), fără cele nepotrivite.
    pub fn kids_grids(&mut self) {
        if !self.kids() {
            return;
        }
        let allowed = &self.viewers.allowed;
        self.movies.mix.retain(|movie| allowed.contains(&movie.id));
        kids_cards(&mut self.series.mix, allowed);
    }

    /// Genurile ecranului Filme: la copii, doar cele cu titluri potrivite și
    /// fără „Groază”, „Thriller” sau „Polițiste”.
    pub fn kids_genres(&self, defs: Vec<GenreDef>) -> Vec<GenreDef> {
        if !self.kids() {
            return defs;
        }
        let mut shown = Vec::new();
        for def in defs {
            let banned = def
                .stremio
                .iter()
                .any(|name| BANNED.contains(&name.as_str()));
            if !banned && self.genre_has_kids(&def.id) {
                shown.push(def);
            }
        }
        shown
    }

    /// Un film potrivit pentru copii e din genul nostru `genre`.
    fn genre_has_kids(&self, genre: &str) -> bool {
        let movies = self.movies.found.addons.iter().chain(&self.movies.mix);
        for movie in movies {
            let fits = movie.genres.iter().any(|id| id == genre);
            if fits && self.viewers.allowed.contains(&movie.id) {
                return true;
            }
        }
        false
    }
}
