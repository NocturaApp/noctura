//! Categoriile aduse de la Cinemeta (`noctura_discover.rs`) ca rânduri pe Acasă.
//! În fiecare rând titlurile sunt în ordinea omului: întâi ce i se potrivește,
//! cu puțin noroc, fără cele pornite deja. Greutatea rândului (`home_order.rs`)
//! vine din felul lui și din cât îi place omului genul.

use crate::discover_fetch::FoundRow;
use crate::discover_plan::Shape;
use crate::film::{Film, film_card};
use crate::home_order::Row;
use crate::jitter::jitter;
use crate::profile::Profile;
use crate::rank::{appeal, done, taste_match};
use crate::taste::Taste;

const ROW_MOST: usize = 20;

pub fn discover_rows(found: &[FoundRow], profile: &Profile, taste: &Taste, seed: u64) -> Vec<Row> {
    let mut rows = Vec::new();
    for row in found {
        let fit = genre_fit(profile, &row.ask.genre);
        let weight = match row.ask.shape {
            Shape::Genre => 0.3 + fit,
            Shape::Best => 0.5 + fit,
            Shape::New => 0.7,
            Shape::Series => 0.2 + fit,
        };
        let shelf = crate::catalog::Shelf {
            name: row.ask.title.current().to_string().into(),
            cards: personal_order(&row.films, profile, taste, seed),
        };
        rows.push(Row { shelf, weight });
    }
    rows
}

fn personal_order(
    films: &[Film],
    profile: &Profile,
    taste: &Taste,
    seed: u64,
) -> Vec<crate::catalog::Card> {
    let mut scored: Vec<(f32, &Film)> = Vec::new();
    for (order, film) in films.iter().enumerate() {
        if done(taste.note_of(&film.id)) {
            continue;
        }
        let score = taste_match(film, profile) + appeal(film, order, films.len());
        scored.push((score + jitter(seed, &film.id), film));
    }
    scored.sort_by(|a, b| b.0.total_cmp(&a.0));
    scored
        .iter()
        .take(ROW_MOST)
        .map(|(_, film)| film_card(film))
        .collect()
}

/// Cât îi place genul, față de genul cel mai plăcut: între -1 și 1.
pub fn genre_fit(profile: &Profile, genre: &str) -> f32 {
    let mut best: f32 = 0.;
    for (key, like) in &profile.likes {
        if key.starts_with("g:") {
            best = best.max(*like);
        }
    }
    if best <= 0. {
        return 0.;
    }
    let like = profile.like(&format!("g:{}", genre.to_lowercase()));
    (like / best).clamp(-1., 1.)
}
