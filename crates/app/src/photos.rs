//! Ecranul Poze: albumele din `indexers/photos/albums.json` (iteme de pe archive.org,
//! din domeniul public), alese din pastile, și grila pozelor albumului. Click pe o
//! poză o deschide mare, în vizualizator. Datele vin prin `noctura_photos.rs`.

use gpui::{App, Context, Div, FocusHandle, ParentElement, Styled, Window, div, px, rgb};

use crate::lang::tr;
use crate::noctura::Noctura;
use crate::photos_albums::Album;
use crate::photos_chips::album_chips;
use crate::photos_grid::photo_grid;
use crate::photos_header::album_header;
use crate::photos_lightbox::lightbox;
use crate::photos_meta::PhotoFile;

#[derive(Clone, Copy, PartialEq)]
pub enum PhotosStatus {
    Idle,
    Loading,
    Done,
    Failed,
    /// Sursa „Internet Archive (imagini)” e oprită din Setări.
    Off,
}

pub struct PhotosState {
    pub albums: Vec<Album>,
    pub status: PhotosStatus,
    /// Albumul ales, ca index în `albums`.
    pub album: usize,
    /// Poza deschisă în vizualizator, ca index în albumul ales.
    pub open: Option<usize>,
    /// De unde intră poza nouă: 1 din dreapta, -1 din stânga, 0 doar apare.
    pub from: f32,
    /// Vizualizatorul ia focusul, ca săgețile și Escape să ajungă la el.
    pub focus: FocusHandle,
    /// Pozele mari care se descarcă acum și cele care n-au mers (chei din `photo_full.rs`).
    pub fetching: Vec<String>,
    pub broken: Vec<String>,
}

impl PhotosState {
    pub fn new(cx: &mut App) -> Self {
        PhotosState {
            albums: Vec::new(),
            status: PhotosStatus::Idle,
            album: 0,
            open: None,
            from: 0.,
            focus: cx.focus_handle(),
            fetching: Vec::new(),
            broken: Vec::new(),
        }
    }

    pub fn current(&self) -> Option<&Album> {
        self.albums.get(self.album)
    }

    /// Pozele albumului ales; goală cât metadatele lui n-au sosit.
    pub fn photos(&self) -> &[PhotoFile] {
        match self.current().and_then(|album| album.meta.as_ref()) {
            Some(meta) => &meta.photos,
            None => &[],
        }
    }

    /// Trece la poza următoare sau la cea anterioară; după ultima vine prima.
    pub fn step(&mut self, forward: bool) {
        let count = self.photos().len();
        let Some(index) = self.open else { return };
        if count == 0 {
            return;
        }
        let (next, from) = match forward {
            true => ((index + 1) % count, 1.),
            false => ((index + count - 1) % count, -1.),
        };
        self.open = Some(next);
        self.from = from;
    }
}

pub fn photos_screen(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let state = &noctura.photos;
    let Some(album) = state.current() else {
        return note(empty_text(state.status));
    };
    // Cheia se schimbă cu albumul și cu fiecare vizită, ca pozele să apară din nou animat.
    let key = noctura.visit * 10 + state.album;
    let mut el = div()
        .flex()
        .flex_col()
        .gap(px(24.))
        .child(album_chips(state, cx))
        .child(album_header(album));
    let Some(meta) = &album.meta else {
        return el.child(note(tr("Se încarcă pozele albumului…")));
    };
    el = el.child(photo_grid(key, album, window, cx)).child(note(tr(
        "Pozele pe care le vezi pe ecran se descarcă primele. Cele estompate urmează.",
    )));
    if let Some(index) = state.open
        && let Some(photo) = meta.photos.get(index)
    {
        el = el.child(lightbox(state, album, photo, window, cx));
    }
    el
}

fn empty_text(status: PhotosStatus) -> &'static str {
    match status {
        PhotosStatus::Failed => tr("Albumele nu s-au putut încărca. Verifică rețeaua din Setări."),
        PhotosStatus::Off => {
            tr("Sursa de imagini e oprită. O poți porni din Setări, la „Surse și add-on-uri”.")
        }
        _ => tr("Se încarcă albumele…"),
    }
}

/// Un rând mic de text: sub grilă sau în locul ei, cât nu e nimic de arătat.
fn note(text: &'static str) -> Div {
    div()
        .text_size(px(13.))
        .text_color(rgb(0x8A93AA))
        .child(text)
}
