//! Filmele de ales la pasul „Ce-ți place?”, ca imagini mici: din genurile alese
//! sau, fără genuri, cele mai populare (`setup_taste_pick.rs`). Un clic le marchează cu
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
use crate::setup_taste_pick::pick_films;
use crate::theme::{ACCENT, SURFACE, TEXT, TEXT_MUTED};
use crate::thumbs_wide::card_image;

/// Filmele de arătat: cele aduse pentru genurile alese (`noctura_setup_taste.rs`),
/// apoi tot ce știe aplicația, toate cu poster; `setup_taste_pick.rs` le alege.
pub fn setup_films(noctura: &Noctura) -> Vec<Film> {
    let mut films = Vec::new();
    for row in &noctura.setup.genre_rows {
        films.extend(row.films.iter().cloned());
    }
    films.extend(film_pool(&noctura.movies).films);
    films.retain(|film| film.kind == "movie" && film.poster.is_some());
    let mut liked = Vec::new();
    for note in &noctura.taste.films {
        if note.liked {
            liked.push(note.id.clone());
        }
    }
    let taste = &noctura.taste;
    pick_films(&films, &taste.genres, &taste.eras, &liked)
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
    // Copia lată (`thumbs_wide.rs`) are cam forma cardului, deci colțurile ei
    // rotunjite rămân în card; 6 px, cât rămâne din 8 în interiorul ramei de 2 px.
    if let Some(picture) = card_image(&card.item.art) {
        let picture = picture.absolute().size_full().rounded(px(6.));
        el = el.child(picture.object_fit(ObjectFit::Cover));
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
