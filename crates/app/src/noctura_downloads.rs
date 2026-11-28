//! Meniul de descărcări ca parte din `Noctura`: ce titlu e în spatele fiecărui torrent
//! (motorul știe doar numele din torrent), redesenarea cât meniul e deschis, ca
//! procentele și viteza să curgă, și „Oprește” pentru un seed.

use std::time::Duration;

use gpui::Context;
use noctura_torrent::Download;

use crate::catalog::Item;
use crate::nav_menu::NavMenu;
use crate::noctura::Noctura;

/// Cât de des se redesenează meniul deschis: destul ca viteza să pară vie.
const TICK: Duration = Duration::from_secs(1);

impl Noctura {
    /// Din `start_movie`: torrentul acesta e al titlului din player.
    pub fn remember_torrent(&mut self, info_hash: &str, item: &Item) {
        self.torrent_titles.retain(|(hash, _)| hash != info_hash);
        self.torrent_titles
            .push((info_hash.to_string(), item.clone()));
    }

    pub fn title_of_torrent(&self, info_hash: &str) -> Option<&Item> {
        for (hash, item) in &self.torrent_titles {
            if hash == info_hash {
                return Some(item);
            }
        }
        None
    }

    pub fn downloads(&self) -> Vec<Download> {
        match &self.torrents {
            Some(engine) => engine.downloads(),
            None => Vec::new(),
        }
    }

    pub fn stop_seeding(&mut self, info_hash: &str, cx: &mut Context<Self>) {
        if let Some(engine) = &self.torrents {
            engine.stop_seeding(info_hash);
        }
        cx.notify();
    }

    /// Din `open_menu`: cifrele cache-ului și redesenarea cât meniul rămâne deschis.
    /// Fiecare deschidere are numărul ei, ca o buclă veche să se oprească singură.
    pub fn watch_downloads_menu(&mut self, cx: &mut Context<Self>) {
        self.refresh_usage(cx);
        self.downloads_watch += 1;
        let mine = self.downloads_watch;
        cx.spawn(async move |noctura, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let open = noctura.update(cx, |noctura, cx| {
                    cx.notify();
                    noctura.menu == Some(NavMenu::Downloads) && noctura.downloads_watch == mine
                });
                if !open.unwrap_or(false) {
                    return;
                }
            }
        })
        .detach();
    }
}
