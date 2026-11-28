//! Cârlig doar pentru dezvoltare, ca `NOCTURA_PHOTOS`: `NOCTURA_MOVIES=1` deschide la
//! pornire ecranul Filme și, după ce sosesc căutările, pune în jurnal pastilele de
//! gen, câte carduri are fiecare și câte miniaturi sunt pe disc. `NOCTURA_MOVIES=horror`
//! alege și genul acela, ca un click pe pastila lui.

use std::time::Duration;

use gpui::{Context, Window};

use crate::catalog::Card;
use crate::movies_list::{MoviesState, movie_cards, shown_genres};
use crate::noctura::{Noctura, Screen};
use crate::thumbs::{download_of, is_ready};

/// Destul cât să răspundă toate genurile și să sosească primele miniaturi.
const WAIT: Duration = Duration::from_secs(20);

impl Noctura {
    pub fn movies_from_env(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wanted = std::env::var("NOCTURA_MOVIES").unwrap_or_default();
        if wanted.trim().is_empty() {
            return;
        }
        self.go(Screen::Movies, window, cx);
        cx.spawn_in(window, async move |noctura, cx| {
            cx.background_executor().timer(WAIT).await;
            let _ = noctura.update(cx, |noctura, cx| {
                if wanted != "1" {
                    noctura.movies.picked = Some(wanted);
                }
                log_movies(&noctura.movies);
                cx.notify();
            });
        })
        .detach();
    }
}

fn log_movies(state: &MoviesState) {
    let mut probe = MoviesState {
        genres: state.genres.clone(),
        found: state.found.clone(),
        picked: None,
        asked: true,
        ..MoviesState::default()
    };
    eprintln!(
        "noctura: NOCTURA_MOVIES, Toate: {}",
        summary(&movie_cards(&probe))
    );
    for def in shown_genres(state) {
        probe.picked = Some(def.id.clone());
        let line = summary(&movie_cards(&probe));
        eprintln!("noctura:   {} ({}): {line}", def.title.current(), def.id);
    }
    eprintln!(
        "noctura: NOCTURA_MOVIES, ales: {:?}, pe ecran: {}",
        state.picked,
        movie_cards(state).len()
    );
}

/// „40 carduri, 12 miniaturi · Titlu 1 | Titlu 2 | Titlu 3”
fn summary(cards: &[Card]) -> String {
    let mut ready = 0;
    let mut first = Vec::new();
    for card in cards {
        if let Some((key, _)) = download_of(&card.item.art)
            && is_ready(&key)
        {
            ready += 1;
        }
        if first.len() < 3 {
            first.push(card.item.name.to_string());
        }
    }
    format!(
        "{} carduri, {ready} miniaturi · {}",
        cards.len(),
        first.join(" | ")
    )
}
