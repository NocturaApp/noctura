//! Cârlige doar pentru dezvoltare, ca `SWELL_PLAY`: verifică fără click-uri
//! căutarea și deschiderea unui rezultat, când ecranul nu poate fi privit.
//! `SWELL_SEARCH=sintel` scrie textul în Căutare la pornire și pune rezultatele în
//! jurnal; cu `SWELL_OPEN_FIRST=1`, primul rezultat se deschide și pornește (iar
//! `SWELL_PLAY_SECONDS` iese din player după câteva secunde). Cu
//! `SWELL_OPEN_FIRST=details` se deschid doar detaliile, fără film (nu descarcă nimic).

use std::time::Duration;

use gpui::{AsyncWindowContext, Context, WeakEntity, Window};

use crate::catalog::Item;
use crate::search::SearchStatus;
use crate::swell::{Screen, Swell};
use crate::swell_dev_open::open_and_play;

/// Cât verificăm dacă a sosit răspunsul și de câte ori, înainte să renunțăm (~60 s).
pub const POLL: Duration = Duration::from_millis(500);
pub const TRIES: usize = 120;

impl Swell {
    pub fn search_from_env(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let query = std::env::var("SWELL_SEARCH").unwrap_or_default();
        if query.trim().is_empty() {
            return;
        }
        self.go(Screen::Search, window, cx);
        self.search.query.text = query;
        self.search_changed(cx);
        let open_first = std::env::var("SWELL_OPEN_FIRST").unwrap_or_default();
        cx.spawn_in(window, async move |swell, cx| {
            let Some(first) = wait_for_results(&swell, cx).await else {
                return;
            };
            match open_first.as_str() {
                "1" => open_and_play(&swell, first, cx, true).await,
                "details" => open_and_play(&swell, first, cx, false).await,
                _ => {}
            }
        })
        .detach();
    }

    /// Rezultatele în jurnal, câte unul pe rând; dă primul, dacă există.
    fn log_results(&self) -> Option<Item> {
        eprintln!("swell: SWELL_SEARCH „{}”:", self.search.asked);
        for card in &self.search.results {
            eprintln!(
                "swell:   {} [{}] {}",
                card.item.name, card.item.id, card.info
            );
        }
        let first = self.search.results.first()?;
        Some(first.item.clone())
    }
}

async fn wait_for_results(swell: &WeakEntity<Swell>, cx: &mut AsyncWindowContext) -> Option<Item> {
    for _ in 0..TRIES {
        cx.background_executor().timer(POLL).await;
        let status = swell.update(cx, |swell, _| swell.search.status).ok()?;
        match status {
            SearchStatus::Done | SearchStatus::Failed => {
                return swell.update(cx, |swell, _| swell.log_results()).ok()?;
            }
            SearchStatus::Idle | SearchStatus::Loading => {}
        }
    }
    eprintln!("swell: SWELL_SEARCH, căutarea n-a răspuns la timp");
    None
}
