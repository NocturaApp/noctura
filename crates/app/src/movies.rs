//! Ecranul Filme: toată biblioteca de filme, cu filtre de gen deasupra.
//! Click pe un card deschide fereastra de detalii, ca pe Acasă.

use gpui::{
    ClickEvent, Context, Div, ParentElement, StatefulInteractiveElement, Styled, div, px, rgb,
};

use crate::card::card;
use crate::chip::chip;
use crate::demo_library::{GENRES, movies};
use crate::grid::grid;
use crate::lang::tr;
use crate::page::page_title;
use crate::swell::Swell;
use crate::theme::TEXT_MUTED;

pub fn movies_screen(swell: &Swell, cx: &mut Context<Swell>) -> Div {
    let picked = GENRES[swell.movies_genre];
    let mut cards = Vec::new();
    for movie in movies() {
        if picked == "Toate" || movie.genre == picked {
            cards.push(card(&movie.card, cx));
        }
    }
    let count = tr("{} filme").replace("{}", &cards.len().to_string());

    div()
        .flex()
        .flex_col()
        .gap(px(24.))
        .child(page_title(
            "Filme",
            "Animații Blender Studio și clasice din domeniul public.",
        ))
        .child(genre_chips(swell.movies_genre, cx))
        .child(
            div()
                .text_size(px(14.))
                .text_color(rgb(TEXT_MUTED))
                .child(count),
        )
        // Cheia grilei se schimbă odată cu genul, ca filtrul nou să apară și el animat.
        .child(grid(swell.visit * 10 + swell.movies_genre, cards))
}

fn genre_chips(current: usize, cx: &mut Context<Swell>) -> Div {
    let mut row = div().flex().flex_wrap().gap(px(10.));
    for (index, genre) in GENRES.iter().enumerate() {
        let pick = cx.listener(move |swell, _: &ClickEvent, _, cx| {
            swell.movies_genre = index;
            cx.notify();
        });
        row = row.child(chip(("genre", index), tr(genre), index == current).on_click(pick));
    }
    row
}
