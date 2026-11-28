//! Metadatele albumelor de poze ca parte din `Swell`: toate odată, pe runtime-ul din
//! `web.rs` (sunt câteva cereri mici, ținute apoi pe disc), ca pastilele să-și arate
//! numărul de poze. Albumul ales își descarcă miniaturile prin `swell_thumbs.rs`.

use futures::StreamExt;
use futures::channel::mpsc;
use gpui::Context;

use crate::archive::file_url;
use crate::photo_full::scan_album;
use crate::photos_meta::AlbumMeta;
use crate::photos_web::load_album;
use crate::swell::Swell;

type Arrived = (String, anyhow::Result<AlbumMeta>);

impl Swell {
    pub fn fetch_albums(&mut self, cx: &mut Context<Self>) {
        let Some(web) = &self.web else {
            return;
        };
        let (done, mut arrived) = mpsc::unbounded::<Arrived>();
        for album in &mut self.photos.albums {
            if album.asked {
                continue;
            }
            album.asked = true;
            let (http, id, done) = (web.http.clone(), album.id.clone(), done.clone());
            web.runtime.spawn(async move {
                let meta = load_album(http, id.clone()).await;
                if let Ok(meta) = &meta {
                    scan_album(&id, &meta.photos);
                }
                let _ = done.unbounded_send((id, meta));
            });
        }
        drop(done);
        cx.spawn(async move |swell, cx| {
            while let Some((id, meta)) = arrived.next().await {
                let update = swell.update(cx, |swell, cx| swell.album_arrived(id, meta, cx));
                if update.is_err() {
                    return;
                }
            }
            // Un runtime oprit (rețea nouă, din Setări) nu mai răspunde; albumele
            // rămase fără metadate se cer din nou la următoarea intrare pe ecran.
            let _ = swell.update(cx, |swell, _| {
                for album in &mut swell.photos.albums {
                    if album.meta.is_none() {
                        album.asked = false;
                    }
                }
            });
        })
        .detach();
    }

    fn album_arrived(
        &mut self,
        id: String,
        meta: anyhow::Result<AlbumMeta>,
        cx: &mut Context<Self>,
    ) {
        for album in &mut self.photos.albums {
            if album.id != id {
                continue;
            }
            match &meta {
                Ok(meta) => eprintln!("swell: album {id}: {} poze", meta.photos.len()),
                // Data viitoare când intri pe ecran se cere din nou.
                Err(error) => eprintln!("swell: albumul {id} n-a venit: {error:#}"),
            }
            album.asked = meta.is_ok();
            album.meta = meta.ok();
            break;
        }
        if self.photos.current().is_some_and(|album| album.id == id) {
            self.fetch_album_thumbs(cx);
        }
        cx.notify();
    }

    pub fn pick_album(&mut self, index: usize, cx: &mut Context<Self>) {
        self.photos.album = index;
        self.photos.open = None;
        self.fetch_album_thumbs(cx);
        cx.notify();
    }

    /// Miniaturile în ordinea grilei, ca rândurile de sus să apară primele.
    fn fetch_album_thumbs(&self, cx: &mut Context<Self>) {
        let Some(album) = self.photos.current() else {
            return;
        };
        let mut urls = Vec::new();
        for photo in self.photos.photos() {
            if let Some(thumb) = &photo.thumb {
                urls.push(file_url(&album.id, thumb));
            }
        }
        self.fetch_pictures(urls, cx);
    }
}
