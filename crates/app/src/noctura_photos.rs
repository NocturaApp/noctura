//! Albumele de poze ca parte din `Noctura`. La prima intrare pe ecranul Poze se citește
//! lista de data trecută (dacă există) și se caută din nou în sursa de imagini, pe
//! runtime-ul din `web.rs`; fiecare listă sosită își cere apoi metadatele albumelor.

use futures::StreamExt;
use futures::channel::mpsc;
use gpui::Context;

use crate::noctura::Noctura;
use crate::photos::PhotosStatus;
use crate::photos_albums::{Album, AlbumRef, read_albums_file, read_saved, save_albums};
use crate::photos_web::search_albums;

impl Noctura {
    /// O singură dată; după o eroare (de pildă VPN-ul lipsea), la următoarea intrare.
    /// Albumele care n-au venit data trecută se cer din nou.
    pub fn load_photos(&mut self, cx: &mut Context<Self>) {
        if !self.archive_images_on() {
            self.photos.status = PhotosStatus::Off;
            return;
        }
        match self.photos.status {
            PhotosStatus::Loading => return,
            PhotosStatus::Done => return self.fetch_albums(cx),
            PhotosStatus::Idle | PhotosStatus::Failed | PhotosStatus::Off => {}
        }
        let Some(web) = &self.web else {
            self.photos.status = PhotosStatus::Failed;
            return;
        };
        self.photos.status = PhotosStatus::Loading;
        let (sent, mut arrived) = mpsc::unbounded::<Vec<AlbumRef>>();
        let searcher = web.searcher.clone();
        web.runtime.spawn(async move {
            let saved = read_saved();
            if !saved.is_empty() {
                let _ = sent.unbounded_send(saved);
            }
            let found = match read_albums_file() {
                Ok(file) => search_albums(searcher, file).await,
                Err(error) => Err(error),
            };
            match found {
                Ok(albums) if !albums.is_empty() => {
                    save_albums(&albums);
                    let _ = sent.unbounded_send(albums);
                }
                Ok(_) => eprintln!("noctura: căutarea albumelor n-a găsit nimic"),
                Err(error) => eprintln!("noctura: albumele de poze n-au venit: {error:#}"),
            }
        });
        cx.spawn(async move |noctura, cx| {
            while let Some(list) = arrived.next().await {
                if noctura
                    .update(cx, |noctura, cx| noctura.albums_arrived(list, cx))
                    .is_err()
                {
                    return;
                }
            }
            let _ = noctura.update(cx, |noctura, cx| noctura.albums_done(cx));
        })
        .detach();
    }

    /// Lista nouă păstrează metadatele albumelor care erau deja aici.
    fn albums_arrived(&mut self, list: Vec<AlbumRef>, cx: &mut Context<Self>) {
        // Cerute înainte ca sursa să fie oprită; acum nu mai au ce căuta pe ecran.
        if self.photos.status == PhotosStatus::Off {
            return;
        }
        let mut old = std::mem::take(&mut self.photos.albums);
        let mut albums = Vec::new();
        for found in list {
            let album = match old.iter().position(|album| album.id == found.id) {
                Some(index) => old.remove(index),
                None => Album {
                    id: found.id,
                    title: found.title,
                    meta: None,
                    asked: false,
                },
            };
            albums.push(album);
        }
        eprintln!("noctura: poze: {} albume", albums.len());
        self.photos.albums = albums;
        if self.photos.album >= self.photos.albums.len() {
            self.photos.album = 0;
        }
        self.fetch_albums(cx);
        cx.notify();
    }

    fn albums_done(&mut self, cx: &mut Context<Self>) {
        if self.photos.status == PhotosStatus::Off {
            return;
        }
        self.photos.status = match self.photos.albums.is_empty() {
            true => PhotosStatus::Failed,
            false => PhotosStatus::Done,
        };
        cx.notify();
    }
}
