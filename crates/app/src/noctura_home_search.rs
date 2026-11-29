//! Căutarea din nou a rândurilor de pe Acasă: câte o căutare pe rând, toate odată
//! pe runtime-ul din `web.rs`. Fiecare rând se înlocuiește când îi sosesc titlurile;
//! un rând care n-a mers își păstrează titlurile de data trecută.

use futures::StreamExt;
use futures::channel::mpsc;
use gpui::Context;

use crate::found_cards::card_of;
use crate::home_disk::{Saved, save_home};
use crate::home_rows::{ROW_MOST, RowItem, row_items};
use crate::noctura::Noctura;
use crate::web_search::search_one;

/// Ce trimite înapoi căutarea unui rând: `id`-ul rândului și titlurile lui.
type Arrived = (String, anyhow::Result<Vec<RowItem>>);

impl Noctura {
    pub fn search_rows(&self, source: String, cx: &mut Context<Self>) {
        let Some(web) = &self.web else {
            return;
        };
        // Toate rândurile din `rows.json` sunt de pe archive.org.
        if !self.archive_on() {
            return;
        }
        let (done, mut arrived) = mpsc::unbounded::<Arrived>();
        for row in &self.home {
            let searcher = web.searcher.clone();
            let (id, query, source) = (row.def.id.clone(), row.def.query.clone(), source.clone());
            let done = done.clone();
            web.runtime.spawn(async move {
                let found = search_one(searcher, source, query).await;
                let items = match found {
                    Ok(results) => Ok(row_items(&results, ROW_MOST)),
                    Err(error) => Err(error),
                };
                let _ = done.unbounded_send((id, items));
            });
        }
        drop(done);
        cx.spawn(async move |noctura, cx| {
            while let Some((id, items)) = arrived.next().await {
                if noctura
                    .update(cx, |noctura, cx| noctura.row_arrived(id, items, cx))
                    .is_err()
                {
                    return;
                }
            }
            let _ = noctura.update(cx, |noctura, _| noctura.save_rows());
        })
        .detach();
    }

    fn row_arrived(
        &mut self,
        id: String,
        items: anyhow::Result<Vec<RowItem>>,
        cx: &mut Context<Self>,
    ) {
        let items = match items {
            Ok(items) if !items.is_empty() => items,
            Ok(_) => {
                eprintln!("noctura: rândul „{id}” n-a găsit nimic; rămân titlurile vechi");
                return;
            }
            Err(error) => {
                eprintln!("noctura: rândul „{id}” n-a mers: {error:#}");
                return;
            }
        };
        eprintln!("noctura: rândul „{id}”: {} titluri", items.len());
        let mut cards = Vec::new();
        for item in &items {
            cards.push(card_of(&item.id, &item.title, item.year));
        }
        for row in &mut self.home {
            if row.def.id == id {
                row.items = items.clone();
            }
        }
        self.refresh_shelves();
        self.fetch_card_thumbs(&cards, cx);
        self.pick_featured(cx);
        cx.notify();
    }

    /// Scrie pe disc titlurile tuturor rândurilor, pe runtime, nu pe firul ferestrei.
    fn save_rows(&self) {
        let Some(web) = &self.web else {
            return;
        };
        let mut saved = Saved::new();
        for row in &self.home {
            saved.insert(row.def.id.clone(), row.items.clone());
        }
        web.runtime.spawn(async move { save_home(&saved) });
    }
}
