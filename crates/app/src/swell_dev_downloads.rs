//! Cârlig doar pentru dezvoltare: `SWELL_DOWNLOADS=40` deschide meniul de descărcări
//! la pornire și, timp de 40 de secunde, scrie în jurnal la fiecare 5 secunde ce ar
//! vedea omul în el: titlul, rândul de sub el și linia cache-ului. Merge împreună cu
//! `SWELL_PLAY` și `SWELL_PLAY_SECONDS`, ca să se vadă și seed-ul de după film. Cu
//! `SWELL_DOWNLOADS_STOP=1`, primul seed văzut se oprește, ca un click pe „Oprește”.

use std::time::Duration;

use gpui::{Context, Window};
use swell_torrent::Doing;

use crate::downloads_words::detail;
use crate::menu_downloads_cache::cache_line;
use crate::nav_menu::NavMenu;
use crate::swell::{Screen, Swell};

const EVERY: Duration = Duration::from_secs(5);

impl Swell {
    pub fn downloads_from_env(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wanted = std::env::var("SWELL_DOWNLOADS").unwrap_or_default();
        let Ok(seconds) = wanted.parse::<u64>() else {
            return;
        };
        let stop = std::env::var("SWELL_DOWNLOADS_STOP").unwrap_or_default() == "1";
        cx.spawn_in(window, async move |swell, cx| {
            for _ in 0..seconds.div_ceil(5) {
                cx.background_executor().timer(EVERY).await;
                let logged = swell.update(cx, |swell, cx| {
                    // Playerul închide meniurile; după el îl deschidem din nou, ca un om.
                    if swell.screen != Screen::Player && swell.menu != Some(NavMenu::Downloads) {
                        swell.open_menu(NavMenu::Downloads, cx);
                    }
                    swell.log_downloads(stop, cx);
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
        eprintln!("swell: SWELL_DOWNLOADS, {} torente", downloads.len());
        for download in &downloads {
            let name = match self.title_of_torrent(&download.info_hash) {
                Some(item) => item.name.to_string(),
                None => download.name.clone(),
            };
            eprintln!("swell:   {name}: {}", detail(download));
        }
        eprintln!("swell:   cache: {:?}", cache_line(self));
        for download in &downloads {
            if stop && download.doing == Doing::Seeding {
                eprintln!("swell:   „Oprește” pe {}", download.name);
                self.stop_seeding(&download.info_hash, cx);
                return;
            }
        }
    }
}
