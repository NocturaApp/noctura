//! Cârlig doar pentru dezvoltare: `NOCTURA_DOWNLOADS=40` deschide meniul de descărcări
//! la pornire și, timp de 40 de secunde, scrie în jurnal la fiecare 5 secunde ce ar
//! vedea omul în el: titlul, rândul de sub el și linia cache-ului. Merge împreună cu
//! `NOCTURA_PLAY` și `NOCTURA_PLAY_SECONDS`, ca să se vadă și seed-ul de după film. Cu
//! `NOCTURA_DOWNLOADS_STOP=1`, primul seed văzut se oprește, ca un click pe „Oprește”.

use std::time::Duration;

use gpui::{Context, Window};
use noctura_torrent::Doing;

use crate::downloads_words::detail;
use crate::menu_downloads_cache::cache_line;
use crate::nav_menu::NavMenu;
use crate::noctura::{Noctura, Screen};

const EVERY: Duration = Duration::from_secs(5);

impl Noctura {
    pub fn downloads_from_env(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wanted = std::env::var("NOCTURA_DOWNLOADS").unwrap_or_default();
        let Ok(seconds) = wanted.parse::<u64>() else {
            return;
        };
        let stop = std::env::var("NOCTURA_DOWNLOADS_STOP").unwrap_or_default() == "1";
        cx.spawn_in(window, async move |noctura, cx| {
            for _ in 0..seconds.div_ceil(5) {
                cx.background_executor().timer(EVERY).await;
                let logged = noctura.update(cx, |noctura, cx| {
                    // Playerul închide meniurile; după el îl deschidem din nou, ca un om.
                    if noctura.screen != Screen::Player && noctura.menu != Some(NavMenu::Downloads)
                    {
                        noctura.open_menu(NavMenu::Downloads, cx);
                    }
                    noctura.log_downloads(stop, cx);
                });
                if logged.is_err() {
                    return;
                }
            }
        })
        .detach();
    }

    fn log_downloads(&mut self, stop: bool, cx: &mut Context<Self>) {
        let downloads = self.downloads();
        eprintln!("noctura: NOCTURA_DOWNLOADS, {} torente", downloads.len());
        for download in &downloads {
            let name = match self.title_of_torrent(&download.info_hash) {
                Some(item) => item.name.to_string(),
                None => download.name.clone(),
            };
            eprintln!("noctura:   {name}: {}", detail(download));
        }
        eprintln!("noctura:   cache: {:?}", cache_line(self));
        for download in &downloads {
            if stop && matches!(download.doing, Doing::Seeding | Doing::Busy) {
                eprintln!("noctura:   „Oprește” pe {}", download.name);
                self.stop_download(&download.info_hash, cx);
                return;
            }
        }
    }
}
