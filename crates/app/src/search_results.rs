//! Rezultatele căutării, sub sugestii. Cu câmpul gol arată biblioteca pe
//! secțiuni, ca ecranul să nu stea gol; cu text, potrivirile și apoi
//! restul filmelor Blender Studio, ca în design.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use gpui::{Context, Div, FontWeight, ParentElement, Styled, div, px};

use crate::anim::fade_up;
use crate::card::card;
use crate::demo_library::{Movie, movies};
use crate::grid::grid;
use crate::lang::tr;
use crate::search_empty::no_results;
use crate::search_match::matches;
use crate::swell::Swell;

pub fn search_results(swell: &Swell, cx: &mut Context<Swell>) -> Div {
    let query = swell.search.query.text.trim().to_string();
    let key = grid_key(swell.visit, &query);
    let mut found = Vec::new();
    let mut rest = Vec::new();
    for movie in movies() {
        match matches(&movie, &query) {
            true => found.push(movie),
            false => rest.push(movie),
        }
    }

    let mut el = div().flex().flex_col().gap(px(40.));
    if query.is_empty() {
        let classics = from_studio(&rest, "Domeniu public", cx);
        el = el.child(section(
            key,
            tr("Tot de la Blender Studio"),
            from_studio(&rest, "Blender Studio", cx),
        ));
        return el.child(section(
            key + 1,
            tr("Clasice din domeniul public"),
            classics,
        ));
    }

    let title = tr("Rezultate pentru „{}”").replace("{}", &query);
    el = match found.is_empty() {
        true => el.child(fade_up(("search-empty", key), 16., no_results(&query))),
        false => el.child(section(key, title, cards_of(&found, cx))),
    };
    let more = from_studio(&rest, "Blender Studio", cx);
    // Dacă toate filmele Blender sunt deja în rezultate, secțiunea ar fi goală.
    if !more.is_empty() {
        el = el.child(section(key + 1, tr("Tot de la Blender Studio"), more));
    }
    el
}

fn section(
    key: usize,
    title: impl Into<gpui::SharedString>,
    cards: Vec<gpui::Stateful<Div>>,
) -> Div {
    let heading = div()
        .text_size(px(22.))
        .font_weight(FontWeight::BOLD)
        .child(title.into());
    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(fade_up(("search-heading", key), 12., heading))
        .child(grid(key, cards))
}

fn cards_of(list: &[Movie], cx: &mut Context<Swell>) -> Vec<gpui::Stateful<Div>> {
    let mut cards = Vec::new();
    for movie in list {
        cards.push(card(&movie.card, cx));
    }
    cards
}

fn from_studio(list: &[Movie], studio: &str, cx: &mut Context<Swell>) -> Vec<gpui::Stateful<Div>> {
    let mut cards = Vec::new();
    for movie in list {
        if movie.studio == studio {
            cards.push(card(&movie.card, cx));
        }
    }
    cards
}

/// O cheie nouă pentru fiecare text căutat (și fiecare vizită), ca rezultatele
/// să reapară animat la fiecare literă. E pară, ca a doua secțiune să ia `key + 1`;
/// rămâne mică, fiindcă `grid` o mai înmulțește cu 1000.
fn grid_key(visit: usize, query: &str) -> usize {
    let mut hasher = DefaultHasher::new();
    query.hash(&mut hasher);
    let text = (hasher.finish() % 500_000) as usize;
    (visit % 1000) * 1_000_000 + text * 2
}
