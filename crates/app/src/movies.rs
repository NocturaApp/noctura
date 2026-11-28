//! Ecranul Filme: filmele din domeniul public de pe Internet Archive și cele din
//! cataloagele add-on-urilor, cu filtre de gen deasupra (`movies_list.rs`). Un gen
//! fără titluri nu primește filtru. Click pe un card deschide fereastra de detalii.

use gpui::{ClickEvent, Context, Div, ParentElement, SharedString, Styled, div, px, rgb};

use crate::card::card;
use crate::chip::chip;
use crate::focus_press::OnPress;
use crate::grid::grid;
use crate::lang::tr;
use crate::load_more::load_more;
use crate::movies_list::{movie_cards, shown_genres};
use crate::page::page_title;
use crate::swell::Swell;
use crate::theme::TEXT_MUTED;

pub fn movies_screen(swell: &Swell, cx: &mut Context<Swell>) -> Div {
    let mut shown = movie_cards(&swell.movies);
    // La profilul „Copii”, doar titlurile potrivite (`kids_swell.rs`).
    swell.kids_only(&mut shown);
    let mut cards = Vec::new();
    for movie in &shown {
        cards.push(card(movie, cx));
    }
    let count = match cards.is_empty() {
        true => tr("Filmele apar aici când răspunde Internet Archive.").to_string(),
        false => tr("{} filme").replace("{}", &cards.len().to_string()),
    };
    let (chips, picked) = genre_chips(swell, cx);
    div()
        .flex()
        .flex_col()
        .gap(px(24.))
        .child(page_title(
            "Filme",
            "Filme din add-on-urile tale și filme din domeniul public de pe Internet Archive.",
        ))
        .child(chips)
        .child(
            div()
                .text_size(px(14.))
                .text_color(rgb(TEXT_MUTED))
                .child(count),
        )
        // Cheia grilei se schimbă odată cu genul, ca filtrul nou să apară și el animat.
        .child(grid(swell.visit * 100 + picked, cards))
        .child(load_more(Swell::more_movies, cx))
}

/// Pastilele și poziția celei alese (0 = „Toate”).
fn genre_chips(swell: &Swell, cx: &mut Context<Swell>) -> (Div, usize) {
    let all = cx.listener(|swell, _: &ClickEvent, _, cx| {
        swell.movies.picked = None;
        cx.notify();
    });
    let mut picked = 0;
    let none = swell.movies.picked.is_none();
    let mut row = div()
        .flex()
        .flex_wrap()
        .gap(px(10.))
        .child(chip(("genre", 0usize), tr("Toate"), none).on_press(all));
    let genres = swell.kids_genres(shown_genres(&swell.movies));
    for (index, def) in genres.into_iter().enumerate() {
        let active = swell.movies.picked.as_deref() == Some(def.id.as_str());
        if active {
            picked = index + 1;
        }
        let label = SharedString::from(def.title.current().to_string());
        let pick = cx.listener(move |swell, _: &ClickEvent, _, cx| {
            swell.movies.picked = Some(def.id.clone());
            cx.notify();
        });
        row = row.child(chip(("genre", index + 1), label, active).on_press(pick));
    }
    (row, picked)
}
