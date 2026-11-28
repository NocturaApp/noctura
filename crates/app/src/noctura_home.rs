//! Rândurile de pe Acasă ca parte din `Noctura`. La pornire citim definițiile și
//! titlurile găsite data trecută (pe runtime-ul din `web.rs`), ca Acasă să apară
//! imediat; apoi fiecare rând își caută titlurile din nou și se înlocuiește singur
//! când sosesc. La final, titlurile noi se scriu pe disc pentru pornirea următoare.

use futures::channel::oneshot;
use gpui::Context;

use crate::home_disk::{Saved, read_home};
use crate::home_rows::{RowDef, RowItem, RowsFile};
use crate::noctura::Noctura;

/// Un rând de pe Acasă: definiția lui și ultimele titluri găsite.
pub struct HomeRow {
    pub def: RowDef,
    pub items: Vec<RowItem>,
}

impl Noctura {
    pub fn load_home(&self, cx: &mut Context<Self>) {
        let Some(web) = &self.web else {
            return;
        };
        let (answer, receiver) = oneshot::channel();
        web.runtime.spawn(async move {
            let _ = answer.send(read_home());
        });
        cx.spawn(async move |noctura, cx| {
            let Ok((rows, saved)) = receiver.await else {
                return;
            };
            let _ = noctura.update(cx, |noctura, cx| noctura.home_read(rows, saved, cx));
        })
        .detach();
    }

    fn home_read(
        &mut self,
        rows: anyhow::Result<RowsFile>,
        mut saved: Saved,
        cx: &mut Context<Self>,
    ) {
        let file = match rows {
            Ok(file) => file,
            Err(error) => {
                eprintln!("noctura: rândurile de pe Acasă lipsesc: {error:#}");
                return;
            }
        };
        let mut hints = Vec::new();
        for hint in file.hints {
            hints.push(hint.into());
        }
        self.search.hints = hints;
        let mut home = Vec::new();
        for def in file.rows {
            let items = saved.remove(&def.id).unwrap_or_default();
            home.push(HomeRow { def, items });
        }
        self.home = home;
        eprintln!(
            "noctura: Acasă din cache: {} rânduri",
            self.shelves_with_items()
        );
        self.refresh_shelves();
        self.fetch_shelf_thumbs(cx);
        self.pick_featured(cx);
        self.search_rows(file.source, cx);
        self.load_addon_rows(cx);
        cx.notify();
    }

    /// Rândurile „Filme populare” și „Seriale populare” vin din cataloagele cerute
    /// și de ecranele Filme și Seriale; fiecare se cere o dată pe vizită a aplicației
    /// și din nou după o schimbare în surse (`forget_movies`).
    pub fn load_addon_rows(&mut self, cx: &mut Context<Self>) {
        self.load_movies(cx);
        self.load_popular_series(cx);
    }

    fn shelves_with_items(&self) -> usize {
        let mut count = 0;
        for row in &self.home {
            if !row.items.is_empty() {
                count += 1;
            }
        }
        count
    }
}
