//! Rândurile de pe Acasă, refăcute din ce știe aplicația: „Continuă vizionarea”
//! din istoric, filmele sărbătorii de acum (`season_row.rs`), „Recomandate pentru
//! tine” (`recommend.rs`), apoi toate celelalte
//! (`home_build.rs`) în ordinea gusturilor omului (`home_order.rs`). Tot aici se
//! amestecă grilele Filme și Seriale (`grid_mix.rs`). Se refac după fiecare film,
//! la sosirea unui rând și la schimbarea limbii (numele rândurilor sunt deja
//! traduse). Tot aici: „Mai multe ca acesta” din detalii. La profilul „Copii”
//! rămân doar titlurile potrivite (`kids_noctura.rs`).

use std::collections::HashSet;

use gpui::Context;

use crate::archive_off::drop_archive_shelves;
use crate::catalog::{Card, ROW_MOST, Shelf};
use crate::film_pool::film_pool;
use crate::grid_mix::{movie_mix, series_mix};
use crate::history::watched;
use crate::history_shelf::continue_shelf;
use crate::home_build::home_rows;
use crate::home_order::ordered;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::profile::profile;
use crate::recommend::recommended;
use crate::season_films::season_now;
use crate::season_row::{season_cards, without_shown};
use crate::taste::now_secs;

/// Câte titluri arată „Mai multe ca acesta”: două rânduri de câte trei.
const RELATED_MOST: usize = 6;

impl Noctura {
    pub fn refresh_shelves(&mut self) {
        let mut shelves = Vec::new();
        if let Some(library) = &self.library {
            if let Some(shelf) = continue_shelf(library) {
                shelves.push(shelf);
            }
            if let Some(featured) = &mut self.featured {
                featured.watched = watched(library, &featured.item.id);
            }
        }
        let now = now_secs();
        let pool = film_pool(&self.movies);
        let profile = profile(&self.taste, &pool, now);
        let seed = self.home_seed;
        self.kids_learn();
        // Sărbătoarea întâi: ține puțin, iar recomandările sunt aici tot anul.
        let today = season_now();
        let mut cards = season_cards(&self.movies.season, today, &profile, &self.taste, seed);
        self.kids_only(&mut cards);
        if let Some(season) = today {
            push_split(&mut shelves, tr(season.title()), cards);
        }
        let mut cards = recommended(&pool, &profile, &self.taste, seed, now);
        self.kids_only(&mut cards);
        without_shown(&mut cards, &shelves);
        push_split(&mut shelves, tr("Recomandate pentru tine"), cards);
        let mut taken = HashSet::new();
        for shelf in &shelves {
            for card in &shelf.cards {
                taken.insert(card.item.id.to_string());
            }
        }
        let mut rows = home_rows(self, &pool, &profile, now);
        self.kids_home(&mut rows);
        shelves.extend(ordered(rows, seed, &mut taken));
        // Și „Continuă vizionarea”, „Lista mea” sau rândurile din cache (`home-rows.json`).
        if !self.archive_on() {
            drop_archive_shelves(&mut shelves);
        }
        self.movies.mix = movie_mix(&pool, &profile, &self.taste, seed, &self.movies.genres);
        self.series.mix = series_mix(&pool, &self.series.popular, &profile, seed);
        self.kids_grids();
        self.note_shown(&shelves);
        self.shelves = shelves;
    }

    /// Miniaturile tuturor cardurilor de pe Acasă (cele gata pe disc se sar repede).
    pub fn fetch_shelf_thumbs(&self, cx: &mut Context<Self>) {
        let mut cards = Vec::new();
        for shelf in &self.shelves {
            cards.extend(shelf.cards.iter().cloned());
        }
        self.fetch_card_thumbs(&cards, cx);
    }

    /// Alte titluri din rândul sau din căutarea în care e titlul `id`.
    pub fn related(&self, id: &str) -> Vec<Card> {
        let mut groups = Vec::new();
        for shelf in &self.shelves {
            groups.push(&shelf.cards);
        }
        groups.push(&self.search.results);
        for cards in groups {
            if cards.iter().any(|card| card.item.id.as_ref() == id) {
                return others(cards, id);
            }
        }
        Vec::new()
    }
}

/// Un rând cu primele titluri pe Acasă și restul pe pagina lui; gol, lipsește.
fn push_split(shelves: &mut Vec<Shelf>, name: &'static str, cards: Vec<Card>) {
    if cards.is_empty() {
        return;
    }
    let mut shelf = Shelf::new(name, cards);
    shelf.more = shelf.cards.split_off(ROW_MOST.min(shelf.cards.len()));
    shelves.push(shelf);
}

fn others(cards: &[Card], id: &str) -> Vec<Card> {
    let mut picked = Vec::new();
    for card in cards {
        if card.item.id.as_ref() == id || picked.len() >= RELATED_MOST {
            continue;
        }
        let mut card = card.clone();
        // „Mai multe ca acesta” nu arată progres: e o recomandare, nu istoric.
        card.watched = None;
        picked.push(card);
    }
    picked
}
