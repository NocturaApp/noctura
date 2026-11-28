//! Cârlig doar pentru dezvoltare, ca `SWELL_SERIES`: `SWELL_PHOTOS=1` deschide la
//! pornire ecranul Poze și pune în jurnal albumele, cu ce scrie sub numele lor și
//! câte miniaturi au sosit. Numărul e albumul ales, de la 0 (`SWELL_PHOTOS=2` e al
//! treilea), iar
//! `SWELL_PHOTOS_OPEN=4` deschide apoi poza de pe poziția 4, așteaptă poza mare și
//! merge o dată spre dreapta, ca săgeata →, scriind ce ar vedea omul.

use std::time::Duration;

use gpui::{AsyncWindowContext, Context, WeakEntity, Window};

use crate::photos::PhotosStatus;
use crate::swell::{Screen, Swell};

const POLL: Duration = Duration::from_millis(500);
const TRIES: usize = 120;

impl Swell {
    pub fn photos_from_env(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Ok(album) = std::env::var("SWELL_PHOTOS")
            .unwrap_or_default()
            .parse::<usize>()
        else {
            return;
        };
        let open = std::env::var("SWELL_PHOTOS_OPEN").unwrap_or_default();
        self.go(Screen::Photos, window, cx);
        cx.spawn_in(window, async move |swell, cx| {
            if !wait(&swell, cx, |swell| swell.albums_loaded()).await {
                eprintln!("swell: SWELL_PHOTOS, albumele n-au venit la timp");
                return;
            }
            let _ = swell.update(cx, |swell, cx| swell.pick_album(album, cx));
            // Miniaturile albumului ales au câteva secunde să sosească.
            cx.background_executor().timer(Duration::from_secs(6)).await;
            let _ = swell.update(cx, |swell, _| swell.log_albums());
            let Ok(index) = open.parse::<usize>() else {
                return;
            };
            open_and_step(&swell, cx, index).await;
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

async fn open_and_step(swell: &WeakEntity<Swell>, cx: &mut AsyncWindowContext, index: usize) {
    let _ = swell.update_in(cx, |swell, window, cx| swell.open_photo(index, window, cx));
    if !wait(swell, cx, |swell| swell.open_photo_settled()).await {
        eprintln!("swell: SWELL_PHOTOS_OPEN, poza mare n-a venit la timp");
    }
    let _ = swell.update(cx, |swell, _| swell.log_open_photo());
    let _ = swell.update(cx, |swell, cx| swell.photo_step(true, cx));
    // Următoarea a fost cerută odată cu prima, deci ar trebui să fie deja aici.
    let _ = swell.update(cx, |swell, _| swell.log_open_photo());
    let _ = wait(swell, cx, |swell| swell.open_photo_settled()).await;
    let _ = swell.update(cx, |swell, _| swell.log_open_photo());
}

async fn wait(
    swell: &WeakEntity<Swell>,
    cx: &mut AsyncWindowContext,
    ready: fn(&Swell) -> bool,
) -> bool {
    for _ in 0..TRIES {
        cx.background_executor().timer(POLL).await;
        match swell.update(cx, |swell, _| ready(swell)) {
            Ok(true) => return true,
            Ok(false) => {}
            Err(_) => return false,
        }
    }
    false
}
