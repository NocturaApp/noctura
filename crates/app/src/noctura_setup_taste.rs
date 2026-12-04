//! Alegerile de la pasul „Ce-ți place?” (`setup_taste.rs`) ca parte din `Noctura`:
//! fiecare clic schimbă `Taste` și îl scrie pe disc, ca o configurare lăsată la
//! jumătate să nu piardă ce s-a ales deja.

use gpui::Context;

use crate::film::Film;
use crate::noctura::{Noctura, Screen};
use crate::setup_taste::ERAS;
use crate::setup_taste_films::setup_films;
use crate::taste::now_secs;

impl Noctura {
    /// La intrarea în pas: filmele populare, dacă nu avem încă nimic, și pozele.
    pub fn prepare_taste_step(&mut self, cx: &mut Context<Self>) {
        if setup_films(self).is_empty() {
            self.fetch_setup_popular(cx);
        }
        for genre in self.taste.genres.clone() {
            self.fetch_setup_genre(&genre, cx);
        }
        self.fetch_setup_thumbs(cx);
    }

    /// Și după ce sosesc categoriile de la Cinemeta (`noctura_discover.rs`).
    pub fn fetch_setup_thumbs(&mut self, cx: &mut Context<Self>) {
        if self.screen != Screen::Setup {
            return;
        }
        let mut cards = Vec::new();
        for film in setup_films(self) {
            cards.push(crate::film::film_card(&film));
        }
        self.fetch_card_thumbs(&cards, cx);
    }

    pub fn toggle_genre(&mut self, name: &str, cx: &mut Context<Self>) {
        let genres = &mut self.taste.genres;
        match genres.iter().position(|genre| genre == name) {
            Some(index) => {
                genres.remove(index);
            }
            None => {
                genres.push(name.to_string());
                self.fetch_setup_genre(name, cx);
            }
        }
        self.save_taste_soon();
        self.queue_start();
        cx.notify();
    }

    /// O epocă poate aduce mai multe decenii („Clasice”); pleacă sau vin toate.
    pub fn toggle_era(&mut self, index: usize, cx: &mut Context<Self>) {
        let decades = ERAS[index].1;
        let eras = &mut self.taste.eras;
        match eras.contains(&decades[0]) {
            true => eras.retain(|era| !decades.contains(era)),
            false => eras.extend_from_slice(decades),
        }
        self.save_taste_soon();
        self.queue_start();
        cx.notify();
    }

    pub fn toggle_favorite(&mut self, film: Film, cx: &mut Context<Self>) {
        let on = !self.taste.note_of(&film.id).is_some_and(|note| note.liked);
        self.taste.liked(&film.id, &film.title, on, now_secs());
        let id = film.id.clone();
        self.taste.learn(film);
        self.save_taste_soon();
        self.queue_note(&id);
        cx.notify();
    }
}
