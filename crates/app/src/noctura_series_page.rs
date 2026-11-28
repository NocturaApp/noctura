//! Ce se face cu o pagină de seriale sosită (`noctura_series_popular.rs`): prima
//! înlocuiește lista, următoarele se adaugă la capăt, fără serialele deja văzute.

use gpui::Context;

use crate::catalog::Card;
use crate::noctura::Noctura;
use crate::paging::Paging;

impl Noctura {
    pub fn series_arrived(
        &mut self,
        skip: usize,
        page: Option<(Vec<Card>, usize)>,
        cx: &mut Context<Self>,
    ) {
        // Fără răspuns ne oprim: altfel semnul de la capăt ar cere la nesfârșit.
        let Some((cards, step)) = page else {
            self.series.paging.advance(0, 0);
            return;
        };
        let mut fresh = Vec::new();
        if skip == 0 {
            self.series.more.clear();
            self.series.paging = Paging::first(step);
            fresh = cards.clone();
            self.series.popular = cards;
            // Și rândul „Seriale populare” de pe Acasă.
            self.refresh_shelves();
            self.pick_featured(cx);
        } else {
            for card in cards {
                let first = self
                    .series
                    .popular
                    .iter()
                    .any(|seen| seen.item.id == card.item.id);
                let later = self
                    .series
                    .more
                    .iter()
                    .any(|seen| seen.item.id == card.item.id);
                if !first && !later {
                    fresh.push(card.clone());
                    self.series.more.push(card);
                }
            }
            self.series.paging.advance(step, fresh.len());
        }
        eprintln!("noctura: seriale din add-on-uri: {} noi", fresh.len());
        self.fetch_card_thumbs(&fresh, cx);
        cx.notify();
    }
}
