//! Miniaturile ca parte din `Swell`: când sosesc carduri noi (căutare, rânduri de
//! pe Acasă, istoric), miniaturile lor se descarcă pe runtime-ul din `web.rs`, iar
//! fiecare card își arată poza imediat ce fișierul ei e pe disc.

use futures::StreamExt;
use futures::channel::mpsc;
use gpui::{Context, SharedString};

use crate::catalog::{Art, Card};
use crate::swell::Swell;
use crate::thumbs::{is_ready, mark_ready};
use crate::thumbs_fetch::{fetch, prune};

/// Câte descărcări merg odată, ca să nu trimitem sute de cereri deodată la archive.org.
const LANES: usize = 4;

impl Swell {
    pub fn fetch_card_thumbs(&self, cards: &[Card], cx: &mut Context<Self>) {
        let mut ids = Vec::new();
        for card in cards {
            if let Art::Thumb(id) = &card.item.art
                && !is_ready(id)
                && !ids.contains(id)
            {
                ids.push(id.clone());
            }
        }
        self.fetch_thumbs(ids, cx);
    }

    fn fetch_thumbs(&self, ids: Vec<SharedString>, cx: &mut Context<Self>) {
        let Some(web) = &self.web else {
            return;
        };
        if ids.is_empty() {
            return;
        }
        let (done, mut arrived) = mpsc::unbounded::<String>();
        // Fiecare „bandă” ia câte una din `LANES` miniaturi, pe rând.
        for lane in 0..LANES {
            let mut mine = Vec::new();
            for (index, id) in ids.iter().enumerate() {
                if index % LANES == lane {
                    mine.push(id.to_string());
                }
            }
            let http = web.http.clone();
            let done = done.clone();
            web.runtime.spawn(async move {
                for id in mine {
                    if fetch(http.clone(), id.clone()).await {
                        let _ = done.unbounded_send(id);
                    }
                }
                prune();
            });
        }
        drop(done);
        cx.spawn(async move |swell, cx| {
            while let Some(id) = arrived.next().await {
                mark_ready(&id);
                if swell.update(cx, |_, cx| cx.notify()).is_err() {
                    return;
                }
            }
        })
        .detach();
    }
}
