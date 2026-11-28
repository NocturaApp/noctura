//! Ecranul Poze: albumele cu fotografii din domeniul public, alese din pastile,
//! și grila pozelor albumului. Click pe o poză o deschide mare, în vizualizator.

use gpui::{
    App, ClickEvent, Context, Div, FocusHandle, FontWeight, ParentElement, Styled, Window, div, px,
    rgb,
};

use crate::chip::chip;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::photos_data::{ALBUMS, SHOWN, photos};
use crate::photos_grid::photo_grid;
use crate::photos_header::album_header;
use crate::photos_lightbox::lightbox;
use crate::swell::Swell;

pub struct PhotosState {
    /// Albumul ales, ca index în `photos_data::ALBUMS`.
    pub album: usize,
    /// Poza deschisă în vizualizator, ca index în albumul ales.
    pub open: Option<usize>,
    /// De unde intră poza nouă: 1 din dreapta, -1 din stânga, 0 doar apare.
    pub from: f32,
    /// Vizualizatorul ia focusul, ca săgețile și Escape să ajungă la el.
    pub focus: FocusHandle,
}

impl PhotosState {
    pub fn new(cx: &mut App) -> Self {
        PhotosState {
            album: 0,
            open: None,
            from: 0.,
            focus: cx.focus_handle(),
        }
    }

    /// Trece la poza următoare sau la cea anterioară; după ultima vine prima.
    pub fn step(&mut self, forward: bool) {
        let Some(index) = self.open else { return };
        let (next, from) = match forward {
            true => ((index + 1) % SHOWN, 1.),
            false => ((index + SHOWN - 1) % SHOWN, -1.),
        };
        self.open = Some(next);
        self.from = from;
    }
}

pub fn photos_screen(swell: &Swell, window: &Window, cx: &mut Context<Swell>) -> Div {
    let state = &swell.photos;
    let album = &ALBUMS[state.album];
    let list = photos(album);
    // Cheia se schimbă cu albumul și cu fiecare vizită, ca pozele să apară din nou animat.
    let key = swell.visit * 10 + state.album;

    let mut el = div()
        .flex()
        .flex_col()
        .gap(px(24.))
        .child(album_chips(state.album, cx))
        .child(album_header(album))
        .child(photo_grid(key, &list, window, cx))
        .child(footnote());
    if let Some(index) = state.open {
        el = el.child(lightbox(state, album, &list[index], window, cx));
    }
    el
}

/// O pastilă pentru fiecare album, cu numărul de poze lângă nume.
fn album_chips(current: usize, cx: &mut Context<Swell>) -> Div {
    let mut row = div().flex().flex_wrap().gap(px(10.));
    for (index, album) in ALBUMS.iter().enumerate() {
        let active = index == current;
        let count_color = match active {
            true => 0x4A536B,
            false => 0x8A93AA,
        };
        let count = div()
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(count_color))
            .child(album.total.to_string());
        let pick = cx.listener(move |swell, _: &ClickEvent, _, cx| {
            swell.photos.album = index;
            cx.notify();
        });
        let pill = chip(("album", index), album.name, active)
            .h(px(40.))
            .gap(px(8.))
            .font_weight(FontWeight::SEMIBOLD)
            .child(count)
            .on_press(pick);
        row = row.child(pill);
    }
    row
}

/// Explicația de sub grilă: de ce unele poze sunt estompate.
fn footnote() -> Div {
    let text = tr("Pozele pe care le vezi pe ecran se descarcă primele. Cele estompate urmează.");
    div()
        .text_size(px(13.))
        .text_color(rgb(0x8A93AA))
        .child(text)
}
