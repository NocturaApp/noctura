//! Poza deschisă în vizualizator ca parte din `Noctura`: o deschide, o schimbă cu
//! ←/→ și descarcă poza mare, plus pe următoarea, ca pasul spre dreapta să fie
//! imediat. Descărcarea merge pe runtime-ul din `web.rs` (`photo_full_fetch.rs`).

use gpui::{Context, Window};

use crate::archive::file_url;
use crate::noctura::Noctura;
use crate::photo_full::{full_key, full_size};
use crate::photo_full_fetch::fetch_full;

impl Noctura {
    pub fn open_photo(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.photos.open = Some(index);
        self.photos.from = 0.;
        // Pozele care n-au mers data trecută (fără rețea, de pildă) se încearcă din nou.
        self.photos.broken.clear();
        window.focus(&self.photos.focus);
        self.fetch_open_photo(cx);
        cx.notify();
    }

    pub fn photo_step(&mut self, forward: bool, cx: &mut Context<Self>) {
        self.photos.step(forward);
        self.fetch_open_photo(cx);
        cx.notify();
    }

    fn fetch_open_photo(&mut self, cx: &mut Context<Self>) {
        let Some(index) = self.photos.open else {
            return;
        };
        let count = self.photos.photos().len();
        if count == 0 {
            return;
        }
        self.fetch_full_photo(index, cx);
        self.fetch_full_photo((index + 1) % count, cx);
    }

    fn fetch_full_photo(&mut self, index: usize, cx: &mut Context<Self>) {
        let (Some(web), Some(album)) = (&self.web, self.photos.current()) else {
            return;
        };
        let Some(photo) = self.photos.photos().get(index) else {
            return;
        };
        let key = full_key(&album.id, &photo.name);
        let state = &self.photos;
        if full_size(&key).is_some() || state.fetching.contains(&key) || state.broken.contains(&key)
        {
            return;
        }
        let url = file_url(&album.id, &photo.name);
        let (answer, receiver) = futures::channel::oneshot::channel();
        let http = web.http.clone();
        let asked = key.clone();
        web.runtime.spawn(async move {
            let _ = answer.send(fetch_full(http, asked, url).await);
        });
        self.photos.fetching.push(key.clone());
        cx.spawn(async move |noctura, cx| {
            let ready = receiver.await.unwrap_or(false);
            let _ = noctura.update(cx, |noctura, cx| {
                noctura.photos.fetching.retain(|seen| *seen != key);
                if !ready {
                    noctura.photos.broken.push(key);
                }
                cx.notify();
            });
        })
        .detach();
    }
}
