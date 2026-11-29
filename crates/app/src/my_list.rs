//! Ecranul Lista mea: titlurile adăugate cu butonul + din fereastra de detalii,
//! ținute pe disc de `my_list_disk.rs`. Când lista e goală, explicăm cum se adaugă
//! un titlu.

use gpui::{Context, Div, ParentElement, SharedString, Styled, div, px, rgb};

use crate::archive_off::is_archive;
use crate::card::card;
use crate::catalog::Card;
use crate::grid::{cards_in_view, grid};
use crate::icon::icon;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::page::page_title;
use crate::theme::TEXT_MUTED;

pub fn my_list_screen(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let mut items = Vec::new();
    for item in &noctura.my_list {
        // Lista rămâne pe disc întreagă; doar nu arătăm ce vine dintr-o sursă oprită.
        if noctura.archive_on() || !is_archive(item) {
            items.push(item.clone());
        }
    }
    let mut cards = Vec::new();
    let count = items.len();
    for item in &items[cards_in_view(noctura.visit, count)] {
        let one = Card {
            item: item.clone(),
            info: SharedString::default(),
            watched: None,
            out_of_cache: false,
            rating: None,
        };
        cards.push(card(&one, cx));
    }
    let body = match count == 0 {
        true => empty(),
        false => grid(noctura.visit, count, cards),
    };
    div()
        .flex()
        .flex_col()
        .gap(px(28.))
        .child(page_title(
            "Lista mea",
            "Ce vrei să vezi mai târziu, pe acest Mac.",
        ))
        .child(body)
}

fn empty() -> Div {
    div()
        .py(px(80.))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(14.))
        .text_color(rgb(TEXT_MUTED))
        .child(icon("plus", 36., TEXT_MUTED))
        .child(div().text_size(px(18.)).child(tr("Lista ta e goală")))
        .child(
            div()
                .text_size(px(14.))
                .child(tr("Deschide un titlu și apasă + ca să-l adaugi aici.")),
        )
}
