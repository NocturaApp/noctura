//! Cârlig doar pentru dezvoltare, ca `NOCTURA_SERIES`: `NOCTURA_PHOTOS=1` deschide la
//! pornire ecranul Poze și pune în jurnal albumele, cu ce scrie sub numele lor și
//! câte miniaturi au sosit. Numărul e albumul ales, de la 0 (`NOCTURA_PHOTOS=2` e al
//! treilea), iar
//! `NOCTURA_PHOTOS_OPEN=4` deschide apoi poza de pe poziția 4, așteaptă poza mare și
//! merge o dată spre dreapta, ca săgeata →, scriind ce ar vedea omul.

use std::time::Duration;

use gpui::{AsyncWindowContext, Context, WeakEntity, Window};

use crate::noctura::{Noctura, Screen};
use crate::photos::PhotosStatus;

const POLL: Duration = Duration::from_millis(500);
const TRIES: usize = 120;

impl Noctura {
    pub fn photos_from_env(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Ok(album) = std::env::var("NOCTURA_PHOTOS")
            .unwrap_or_default()
            .parse::<usize>()
        else {
            return;
        };
        let open = std::env::var("NOCTURA_PHOTOS_OPEN").unwrap_or_default();
        self.go(Screen::Photos, window, cx);
        cx.spawn_in(window, async move |noctura, cx| {
            if !wait(&noctura, cx, |noctura| noctura.albums_loaded()).await {
                eprintln!("noctura: NOCTURA_PHOTOS, albumele n-au venit la timp");
                return;
            }
            let _ = noctura.update(cx, |noctura, cx| noctura.pick_album(album, cx));
            // Miniaturile albumului ales au câteva secunde să sosească.
            cx.background_executor().timer(Duration::from_secs(6)).await;
            let _ = noctura.update(cx, |noctura, _| noctura.log_albums());
            let Ok(index) = open.parse::<usize>() else {
                return;
            };
            open_and_step(&noctura, cx, index).await;
        })
        .detach();
    }

    /// Lista a venit și fiecare album și-a primit metadatele (sau n-a mai așteptat nimic).
    fn albums_loaded(&self) -> bool {
        if self.photos.status == PhotosStatus::Loading || self.photos.albums.is_empty() {
            return false;
        }
        self.photos
            .albums
            .iter()
            .all(|album| album.meta.is_some() || !album.asked)
    }
}

async fn open_and_step(noctura: &WeakEntity<Noctura>, cx: &mut AsyncWindowContext, index: usize) {
    let _ = noctura.update_in(cx, |noctura, window, cx| {
        noctura.open_photo(index, window, cx)
    });
    if !wait(noctura, cx, |noctura| noctura.open_photo_settled()).await {
        eprintln!("noctura: NOCTURA_PHOTOS_OPEN, poza mare n-a venit la timp");
    }
    let _ = noctura.update(cx, |noctura, _| noctura.log_open_photo());
    let _ = noctura.update(cx, |noctura, cx| noctura.photo_step(true, cx));
    // Următoarea a fost cerută odată cu prima, deci ar trebui să fie deja aici.
    let _ = noctura.update(cx, |noctura, _| noctura.log_open_photo());
    let _ = wait(noctura, cx, |noctura| noctura.open_photo_settled()).await;
    let _ = noctura.update(cx, |noctura, _| noctura.log_open_photo());
}

async fn wait(
    noctura: &WeakEntity<Noctura>,
    cx: &mut AsyncWindowContext,
    ready: fn(&Noctura) -> bool,
) -> bool {
    for _ in 0..TRIES {
        cx.background_executor().timer(POLL).await;
        match noctura.update(cx, |noctura, _| ready(noctura)) {
            Ok(true) => return true,
            Ok(false) => {}
            Err(_) => return false,
        }
    }
    false
}
