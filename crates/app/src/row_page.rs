//! Pagina unui rând de pe Acasă, deschisă cu un clic pe titlul lui: toate
//! titlurile rândului (`Shelf::more` după cele de pe Acasă), într-o grilă, ca
//! „Explorează tot” la Netflix. Rândul e copiat la deschidere, ca pagina să nu
//! se schimbe sub ochii omului când Acasă se reface în fundal.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px, rgb,
};

use crate::card::card;
use crate::focus_press::OnPress;
use crate::grid::{cards_in_view, grid};
use crate::icon::icon;
use crate::lang::tr;
use crate::layout;
use crate::noctura::{Noctura, Screen};
use crate::theme::{TEXT, TEXT_MUTED};

pub fn row_page_screen(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let Some(shelf) = &noctura.row_page else {
        return div();
    };
    let all: Vec<_> = shelf.cards.iter().chain(&shelf.more).collect();
    let count = all.len();
    let mut cards = Vec::new();
    for one in &all[cards_in_view(noctura.visit, count)] {
        cards.push(card(one, cx));
    }
    let title = div()
        .text_size(px(layout::pick(40., 30.)))
        .font_weight(FontWeight::BOLD)
        .child(shelf.name.clone());
    div()
        .flex()
        .flex_col()
        .gap(px(20.))
        .child(back(cx))
        .child(title)
        .child(grid(noctura.visit, count, cards))
}

/// „‹ Acasă”: înapoi pe Acasă, cu rândurile cum erau (fără altă amestecare).
fn back(cx: &mut Context<Noctura>) -> Stateful<Div> {
    div()
        .id("row-page-back")
        .flex()
        .items_center()
        .gap(px(4.))
        .text_size(px(15.))
        .text_color(rgb(TEXT_MUTED))
        .cursor_pointer()
        .hover(|s| s.text_color(rgb(TEXT)))
        .child(icon("chevron-left", 16., TEXT_MUTED))
        .child(tr("Acasă"))
        .on_press(
            cx.listener(|noctura, _: &ClickEvent, window, cx| noctura.go(Screen::Home, window, cx)),
        )
}
