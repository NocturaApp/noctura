//! Rezultatele căutării, sub sugestii: cu câmpul gol, o scurtă explicație; cât se
//! caută, rezultatele de până acum (sau „Se caută…”); apoi cardurile găsite, mesajul
//! „Niciun rezultat” ori, dacă nicio sursă n-a răspuns, o eroare.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use gpui::{Context, Div, FontWeight, ParentElement, Stateful, Styled, div, px, rgb};

use crate::anim::fade_up;
use crate::card::card;
use crate::grid::{cards_in_view, grid};
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::search::SearchStatus;
use crate::search_empty::{no_results, search_failed};
use crate::theme::TEXT_MUTED;

pub fn search_results(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let search = &noctura.search;
    let key = grid_key(noctura.visit, &search.asked);
    let el = div().flex().flex_col().gap(px(40.));
    match search.status {
        SearchStatus::Idle => el.child(note(tr(
            "Scrie un titlu, un regizor sau un actor. Căutăm în toate sursele de filme.",
        ))),
        SearchStatus::Loading if search.results.is_empty() => {
            let typed = search.query.text.trim();
            el.child(note(&tr("Se caută „{}”…").replace("{}", typed)))
        }
        SearchStatus::Failed => el.child(fade_up(("search-failed", key), 16., search_failed())),
        SearchStatus::Done if search.results.is_empty() => el.child(fade_up(
            ("search-empty", key),
            16.,
            no_results(&search.asked),
        )),
        SearchStatus::Loading | SearchStatus::Done => {
            let title = tr("Rezultate pentru „{}”").replace("{}", &search.asked);
            let count = search.results.len();
            let mut cards = Vec::new();
            for c in &search.results[cards_in_view(key, count)] {
                cards.push(card(c, cx));
            }
            el.child(section(key, title, count, cards))
        }
    }
}

fn note(text: &str) -> Div {
    div()
        .text_size(px(16.))
        .text_color(rgb(TEXT_MUTED))
        .child(text.to_string())
}

fn section(key: usize, title: String, count: usize, cards: Vec<Stateful<Div>>) -> Div {
    let heading = div()
        .text_size(px(22.))
        .font_weight(FontWeight::BOLD)
        .child(title);
    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(fade_up(("search-heading", key), 12., heading))
        .child(grid(key, count, cards))
}

/// O cheie nouă pentru fiecare căutare terminată (și fiecare vizită), ca
/// rezultatele noi să apară animat; rămâne mică, fiindcă `grid` o înmulțește cu 1000.
fn grid_key(visit: usize, asked: &str) -> usize {
    let mut hasher = DefaultHasher::new();
    asked.hash(&mut hasher);
    let text = (hasher.finish() % 500_000) as usize;
    (visit % 1000) * 1_000_000 + text * 2
}
