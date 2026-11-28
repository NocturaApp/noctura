//! Ecranul Seriale: părțile serialului Flash Gordon ca niște carduri. Click pe
//! un card deschide fereastra serialului, cu lista de capitole a acelei părți.

use gpui::{
    App, Context, Div, FocusHandle, FontWeight, ParentElement, Styled, Window, div, px, rgb,
};

use crate::grid::grid;
use crate::lang::tr;
use crate::page::page_title;
use crate::series_card::part_card;
use crate::series_data::PARTS;
use crate::series_dialog::series_layer;
use crate::swell::Swell;
use crate::theme::TEXT_MUTED;

pub struct SeriesState {
    /// Vizita ecranului în care s-a deschis fereastra. `Swell::go` nu știe de ea,
    /// așa că o ascundem când vizita s-a schimbat, ca la întoarcere să nu fie tot deschisă.
    pub open: Option<usize>,
    /// Partea aleasă, ca index în `PARTS`.
    pub part: usize,
    /// Părțile păstrate întregi pe disc.
    pub kept: [bool; 3],
    /// Fereastra ia focusul, ca Escape s-o închidă.
    pub focus: FocusHandle,
}

impl SeriesState {
    pub fn new(cx: &mut App) -> Self {
        SeriesState {
            open: None,
            part: 0,
            kept: [false; 3],
            focus: cx.focus_handle(),
        }
    }
}

impl Swell {
    pub fn open_series(&mut self, part: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.series.open = Some(self.visit);
        self.series.part = part;
        self.menu = None;
        window.focus(&self.series.focus);
        cx.notify();
    }

    pub fn close_series(&mut self, cx: &mut Context<Self>) {
        self.series.open = None;
        cx.notify();
    }
}

pub fn series_screen(swell: &Swell, window: &Window, cx: &mut Context<Swell>) -> Div {
    let mut cards = Vec::new();
    for index in 0..PARTS.len() {
        cards.push(part_card(index, cx));
    }
    let el = div()
        .flex()
        .flex_col()
        .gap(px(24.))
        .child(page_title(
            "Seriale",
            "Seriale de cinema din domeniul public, împărțite în capitole.",
        ))
        .child(series_heading())
        .child(grid(swell.visit, cards));
    match swell.series.open == Some(swell.visit) {
        true => el.child(series_layer(swell, window, cx)),
        false => el,
    }
}

fn series_heading() -> Div {
    div()
        .flex()
        .items_baseline()
        .gap(px(12.))
        .child(
            div()
                .text_size(px(22.))
                .font_weight(FontWeight::BOLD)
                .child("Flash Gordon"),
        )
        .child(
            div()
                .text_size(px(14.))
                .text_color(rgb(TEXT_MUTED))
                .child(tr("1936–1940 · 3 părți · 40 de capitole")),
        )
}
