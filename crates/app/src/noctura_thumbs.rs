//! Miniaturile ca parte din `Noctura`: când sosesc carduri noi (căutare, rânduri de
//! pe Acasă, istoric) sau fundalul unui titlu, pozele se descarcă pe runtime-ul din
//! `web.rs`, iar fiecare card își arată poza imediat ce fișierul ei e pe disc.

use futures::StreamExt;
use futures::channel::mpsc;
use gpui::Context;

use crate::catalog::Card;
use crate::noctura::Noctura;
use crate::thumbs::{download_of, is_ready, mark_ready, picture_key};
use crate::thumbs_fetch::{fetch, prune};
use crate::thumbs_waiting::{done_waiting, wait_for};

/// Câte descărcări merg odată, ca să nu trimitem sute de cereri deodată la archive.org.
const LANES: usize = 4;

impl Noctura {
    pub fn fetch_card_thumbs(&self, cards: &[Card], cx: &mut Context<Self>) {
        let mut wanted: Vec<(String, String)> = Vec::new();
        for card in cards {
            if let Some((key, url)) = download_of(&card.item.art)
                && !is_ready(&key)
                && !wanted.iter().any(|(seen, _)| *seen == key)
            {
                wanted.push((key, url));
            }
        }
        self.fetch_thumbs(wanted, cx);
        self.translate_cards(cards, cx);
    }

    /// O singură poză de pe web, de exemplu fundalul din fereastra de detalii.
    pub fn fetch_picture(&self, url: &str, cx: &mut Context<Self>) {
        let key = picture_key(url);
        if !is_ready(&key) {
            self.fetch_thumbs(vec![(key, url.to_string())], cx);
        }
    }

    /// Mai multe poze de pe web deodată, de exemplu imaginile episoadelor unui serial.
    pub fn fetch_pictures(&self, urls: Vec<String>, cx: &mut Context<Self>) {
        let mut wanted: Vec<(String, String)> = Vec::new();
        for url in urls {
            let key = picture_key(&url);
            if !is_ready(&key) && !wanted.iter().any(|(seen, _)| *seen == key) {
                wanted.push((key, url));
            }
        }
        self.fetch_thumbs(wanted, cx);
    }

    /// `wanted`: perechi (numele din cache, adresa).
    fn fetch_thumbs(&self, wanted: Vec<(String, String)>, cx: &mut Context<Self>) {
        let Some(web) = &self.web else {
            return;
        };
        if wanted.is_empty() {
            return;
        }
        // Cât sunt pe drum, cardurile lor pulsează (`skeleton.rs`).
        for (key, _) in &wanted {
            wait_for(key);
        }
        let (done, mut arrived) = mpsc::unbounded::<String>();
        // Fiecare „bandă” ia câte una din `LANES` poze, pe rând.
        for lane in 0..LANES {
            let mut mine = Vec::new();
            for (index, pair) in wanted.iter().enumerate() {
                if index % LANES == lane {
                    mine.push(pair.clone());
                }
            }
            let http = web.http.clone();
            let done = done.clone();
            web.runtime.spawn(async move {
                for (key, url) in mine {
                    match fetch(http.clone(), key.clone(), url).await {
                        true => {
                            let _ = done.unbounded_send(key);
                        }
                        false => done_waiting(&key),
                    }
                }
                prune();
            });
        }
        drop(done);
        cx.spawn(async move |noctura, cx| {
            while let Some(key) = arrived.next().await {
                mark_ready(&key);
                done_waiting(&key);
                if noctura.update(cx, |_, cx| cx.notify()).is_err() {
                    return;
                }
            }
        })
        .detach();
    }
}
