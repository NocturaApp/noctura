//! Filmele de ales la pasul „Ce-ți place?”: cele mai populare pe care le știe
//! aplicația acum (`film_pool.rs`), ca imagini mici. Un clic le marchează cu
//! „îmi place”; motorul ia de la ele genul, regizorul, actorii și deceniul.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ObjectFit, ParentElement, Stateful,
    Styled, StyledImage, div, px, relative, rgb, rgba,
};

use crate::film::{Film, film_card};
use crate::film_pool::film_pool;
use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::theme::{ACCENT, SURFACE, TEXT, TEXT_MUTED};
use crate::thumbs::art_image;

/// Destule cât să găsească omul ceva cunoscut, nu cât să-l obosească.
const SHOWN: usize = 24;

/// Filmele populare cu poster, în ordinea popularității.
pub fn setup_films(noctura: &Noctura) -> Vec<Film> {
    let mut films = Vec::new();
    for film in film_pool(&noctura.movies).films {
        if film.kind == "movie" && film.poster.is_some() && films.len() < SHOWN {
            films.push(film);
        }
    }
    films
}

pub fn favorite_films(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let films = setup_films(noctura);
    if films.is_empty() {
        // Catalogul vine de la Cinemeta în câteva secunde (`noctura_setup_taste.rs`).
        return div()
            .text_size(px(15.))
            .text_color(rgb(TEXT_MUTED))
            .child(tr("Se încarcă filmele…"));
    }
    let mut grid = div().grid().grid_cols(4).gap(px(10.));
    for (index, film) in films.into_iter().enumerate() {
        let on = noctura
            .taste
            .note_of(&film.id)
            .is_some_and(|note| note.liked);
        grid = grid.child(tile(index, film, on, cx));
    }
    grid
}

fn tile(index: usize, film: Film, on: bool, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let card = film_card(&film);
    let ring = match on {
        true => ACCENT,
        false => SURFACE,
    };
    let mut el = div()
        .id(("setup-film", index))
        .relative()
        .h(px(118.))
        .overflow_hidden()
        .rounded(px(8.))
        .border_2()
        .border_color(rgb(ring))
        .bg(rgb(SURFACE))
        .cursor_pointer()
        .on_press(cx.listener(move |noctura, _: &ClickEvent, _, cx| {
            noctura.toggle_favorite(film.clone(), cx)
        }));
    if let Some(picture) = art_image(&card.item.art) {
        el = el.child(picture.absolute().size_full().object_fit(ObjectFit::Cover));
    }
    el = el
        .child(div().absolute().size_full().bg(rgba(0x00000066)))
        .child(
            div()
                .absolute()
                .left(px(10.))
                .right(px(10.))
                .bottom(px(8.))
                .text_size(px(14.))
                .font_weight(FontWeight::BOLD)
                .line_height(relative(1.1))
                .child(card.item.name.clone()),
        );
    match on {
        true => el.child(
            div()
                .absolute()
                .top(px(8.))
                .right(px(8.))
                .child(icon("check", 18., TEXT)),
        ),
        false => el,
    }
}
