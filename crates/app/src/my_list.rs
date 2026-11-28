//! Ecranul Lista mea: titlurile adăugate cu butonul + din fereastra de detalii.
//! Când lista e goală, explicăm cum se adaugă un titlu.

use gpui::{Context, Div, ParentElement, SharedString, Styled, div, px, rgb};

use crate::card::card;
use crate::catalog::{Card, Item};
use crate::demo_torrents::demo_item;
use crate::grid::grid;
use crate::icon::icon;
use crate::lang::tr;
use crate::page::page_title;
use crate::swell::Swell;
use crate::theme::TEXT_MUTED;

pub fn my_list_screen(swell: &Swell, cx: &mut Context<Swell>) -> Div {
    let mut cards = Vec::new();
    for item in &swell.my_list {
        let one = Card {
            item: item.clone(),
            info: SharedString::default(),
            watched: None,
            out_of_cache: false,
        };
        cards.push(card(&one, cx));
    }
    let body = match cards.is_empty() {
        true => empty(),
        false => grid(swell.visit, cards),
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

/// Lista de la prima pornire, din titlurile demo; încă nu se scrie pe disc.
pub fn start_list() -> Vec<Item> {
    let mut list = Vec::new();
    for name in ["Cosmos Laundromat", "Metropolis"] {
        if let Some(item) = demo_item(name) {
            list.push(item);
        }
    }
    list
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
