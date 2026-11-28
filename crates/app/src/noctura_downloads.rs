//! Meniul de descărcări ca parte din `Noctura`: ce titlu e în spatele fiecărui torrent
//! (motorul știe doar numele din torrent), redesenarea cât meniul e deschis, ca
//! procentele și viteza să curgă, și „Oprește” pentru ce încă descarcă
//! sau trimite altora.

use std::time::Duration;

use gpui::Context;
use noctura_torrent::{Doing, Download};

use crate::catalog::Item;
use crate::nav_menu::NavMenu;
use crate::noctura::Noctura;

/// Cât de des se redesenează meniul deschis: destul ca viteza să pară vie.
const TICK: Duration = Duration::from_secs(1);
/// Cât lăsăm eliberarea obișnuită a torrentului să lucreze înainte de curățenie.
const STRAYS_AFTER: Duration = Duration::from_secs(6);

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

    /// Fără player deschis, nimic nu e „în player”: un torrent rămas pornit apare
    /// ca o descărcare oarecare, cu „Oprește”, până îl oprește `stop_strays_soon`.
    pub fn downloads(&self) -> Vec<Download> {
        let Some(engine) = &self.torrents else {
            return Vec::new();
        };
        let mut list = engine.downloads();
        if self.player.is_none() {
            for download in &mut list {
                if download.doing == Doing::Playing {
                    download.doing = Doing::Busy;
                }
            }
        }
        list
    }

    /// „Oprește” din meniu: pe pauză acum, cu ce s-a descărcat păstrat pe disc.
    pub fn stop_download(&mut self, info_hash: &str, cx: &mut Context<Self>) {
        if let Some(engine) = &self.torrents {
            engine.stop_download(info_hash);
        }
        cx.notify();
    }

    /// După ieșirea din player: ce mai descarcă fără film deschis se oprește. Așteptăm
    /// puțin, ca eliberarea obișnuită să apuce să pornească seed-urile.
    pub fn stop_strays_soon(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |noctura, cx| {
            cx.background_executor().timer(STRAYS_AFTER).await;
            let _ = noctura.update(cx, |noctura, _| {
                if let (None, Some(engine)) = (&noctura.player, &noctura.torrents) {
                    engine.stop_strays();
                }
            });
        })
        .detach();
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
