//! Cârlig doar pentru dezvoltare, ca `NOCTURA_DETAILS`: `NOCTURA_SERIES=Flash Gordon`
//! deschide la pornire ecranul Seriale și fereastra serialului cu acest nume (un
//! card de acolo) sau cu acest id IMDb (`tt…`, un serial din Cinemeta) și pune în
//! jurnal episoadele, cu ce scrie la fiecare. `NOCTURA_SERIES_PLAY=3` pornește apoi
//! episodul de pe poziția 3 (de la 0) din listă, ca un click pe rândul lui, iar
//! `NOCTURA_SEEK` (`noctura_dev_seek.rs`) sare spre finalul lui.

use std::time::Duration;

use gpui::{AsyncWindowContext, Context, WeakEntity, Window};

use crate::catalog::{Art, Item, Origin};
use crate::noctura::Noctura;
use crate::series_list::series_cards;
use crate::series_note::note;
use crate::series_words::{continue_label, episode_name, kicker};

const POLL: Duration = Duration::from_millis(500);
const TRIES: usize = 120;

impl Noctura {
    pub fn series_from_env(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wanted = std::env::var("NOCTURA_SERIES").unwrap_or_default();
        let Some(item) = self.series_item(wanted.trim()) else {
            return;
        };
        self.open_show(item, None, window, cx);
        let play = std::env::var("NOCTURA_SERIES_PLAY").unwrap_or_default();
        cx.spawn_in(window, async move |noctura, cx| {
            if !wait_until_loaded(&noctura, cx).await {
                return;
            }
            let Ok(index) = play.parse::<usize>() else {
                return;
            };
            let _ = noctura.update_in(cx, |noctura, window, cx| {
                noctura.play_episode(index, window, cx);
                noctura.leave_after_env(window, cx);
                noctura.seek_from_env(window, cx);
            });
        })
        .detach();
    }

    fn series_item(&self, wanted: &str) -> Option<Item> {
        if wanted.is_empty() {
            return None;
        }
        if wanted.starts_with("tt") {
            return Some(Item {
                id: wanted.to_string().into(),
                name: wanted.to_string().into(),
                art: Art::Poster("".into()),
                file: None,
                origin: Origin::Addon {
                    kind: "series".into(),
                },
                stream: None,
                episode: None,
            });
        }
        let cards = series_cards(self);
        let found = cards.iter().find(|card| card.item.name.as_ref() == wanted);
        found.map(|card| card.item.clone())
    }

    /// `true` după ce metadatele serialului s-au încărcat; atunci le scrie în jurnal.
    fn log_series(&self) -> bool {
        let Some(show) = &self.series.show else {
            return false;
        };
        if !show.loaded {
            return false;
        }
        eprintln!(
            "noctura: serial {}: {} · sezonul {}",
            show.item.id,
            kicker(show),
            self.series.season
        );
        for (index, episode) in show.episodes().iter().enumerate() {
            let seen = note(show, index);
            eprintln!(
                "noctura:   [{index}] S{} {} „{}” · {} · {:?} min · {:?}",
                episode.season,
                episode.number,
                episode_name(episode),
                seen.text,
                episode.minutes,
                episode.file
            );
        }
        if let Some(index) = show.resume_index()
            && let Some(episode) = show.episodes().get(index)
        {
            eprintln!("noctura:   buton: {}", continue_label(show, episode));
        }
        true
    }
}

async fn wait_until_loaded(noctura: &WeakEntity<Noctura>, cx: &mut AsyncWindowContext) -> bool {
    for _ in 0..TRIES {
        cx.background_executor().timer(POLL).await;
        match noctura.update(cx, |noctura, _| noctura.log_series()) {
            Ok(true) => return true,
            Ok(false) => {}
            Err(_) => return false,
        }
    }
    eprintln!("noctura: NOCTURA_SERIES, metadatele n-au venit la timp");
    false
}
