//! Cere de la TMDB titlurile traduse ale cardurilor sosite (vezi `tmdb_titles.rs`).
//! Pornește odată cu miniaturile, din `fetch_card_thumbs`, deci merge pentru toate
//! listele: catalog, căutare, Acasă. Răspunsurile stau pe disc (`tmdb_local.rs`),
//! deci un titlu se cere o singură dată pe limbă.

use futures::channel::oneshot;
use futures::future::join_all;
use gpui::Context;

use crate::catalog::Card;
use crate::lang::current;
use crate::noctura::Noctura;
use crate::tmdb_local::cached_local;
use crate::tmdb_titles::{ask_once, remember};

/// Câte cereri deodată: destul de repede pentru o pagină de catalog, dar fără să
/// trimitem sute deodată către TMDB.
const AT_ONCE: usize = 8;

impl Noctura {
    pub fn translate_cards(&self, cards: &[Card], cx: &mut Context<Self>) {
        let Some(web) = &self.web else {
            return;
        };
        let lang = current();
        let mut ids = Vec::new();
        for card in cards {
            if ask_once(&card.item.id, lang) {
                ids.push(card.item.id.to_string());
            }
        }
        if ids.is_empty() {
            return;
        }
        let (answer, receiver) = oneshot::channel();
        let http = web.http.clone();
        web.runtime.spawn(async move {
            for group in ids.chunks(AT_ONCE) {
                let asks = group.iter().map(|id| cached_local(&http, id, lang));
                for (id, local) in group.iter().zip(join_all(asks).await) {
                    if let Some(local) = local {
                        remember(id, lang, &local.title);
                    }
                }
            }
            let _ = answer.send(());
        });
        cx.spawn(async move |noctura, cx| {
            if receiver.await.is_ok() {
                let _ = noctura.update(cx, |_, cx| cx.notify());
            }
        })
        .detach();
    }
}
