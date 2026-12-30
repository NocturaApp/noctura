//! Cache-ul și seed-ul ca parte din `Noctura` (PLAN.md, secțiunile 6 și 7): ce
//! află motorul de torrent din Setări, curățenia de la pornire și cifrele reale
//! pentru fila „Stocare și seed”. Motorul face totul pe firele lui; fereastra doar
//! îi spune ce s-a ales și primește cifrele pe un canal, fără să aștepte discul.

use std::time::Duration;

use gpui::Context;
use noctura_torrent::{CacheMode as EngineCache, GB, Policy};

use crate::noctura::Noctura;
use crate::prefs::CacheMode;

/// Cât trimite altora un film terminat: o oră (PLAN.md, secțiunea 7).
const SEED_TIME: Duration = Duration::from_secs(60 * 60);

impl Noctura {
    /// Alegerile de acum, în forma pe care o înțelege motorul.
    pub fn cache_policy(&self) -> Policy {
        let cache = match self.prefs.cache {
            CacheMode::AfterWatch => EngineCache::AfterWatch,
            CacheMode::Limit => EngineCache::Limit(self.prefs.cache_limit as u64 * GB),
            CacheMode::KeepAll => EngineCache::KeepAll,
        };
        // Motorul vede folderele din cache, nu titlurile: pentru Internet Archive,
        // folderul torrentului are chiar numele identificatorului.
        let keep = self.kept.clone();
        let seed_for = match self.prefs.seed {
            true => Some(seed_time()),
            false => None,
        };
        Policy {
            cache,
            keep,
            seed_for,
        }
    }

    /// Trimite motorului alegerile și pornește o curățenie, de exemplu la pornire.
    /// Tot aici aflăm și cât loc e liber: se cheamă la fiecare motor nou, iar pe alt
    /// disc cifra veche ar alege o variantă care nu încape și filmul n-ar porni.
    pub fn clean_cache(&self, cx: &mut Context<Self>) {
        if let Some(engine) = &self.torrents {
            engine.set_policy(self.cache_policy());
            engine.clean();
        }
        self.refresh_usage(cx);
    }

    /// Citește din nou cât ocupă cache-ul și cât e liber, pentru fila „Stocare”.
    pub fn refresh_usage(&self, cx: &mut Context<Self>) {
        let Some(engine) = &self.torrents else {
            return;
        };
        let answer = engine.usage();
        let folder = self.cache_dir.path.clone();
        cx.spawn(async move |noctura, cx| {
            if let Ok(usage) = answer.await {
                let _ = noctura.update(cx, |noctura, cx| {
                    // Un răspuns întârziat, de pe discul dinainte, nu mai e adevărat.
                    if noctura.cache_dir.path != folder {
                        return;
                    }
                    noctura.cache_usage = Some(usage);
                    cx.notify();
                });
            }
        })
        .detach();
    }
}

/// `NOCTURA_SEED_SECONDS=20` scurtează seed-ul, ca pauza de după el să poată fi
/// verificată în jurnal fără să aștepți o oră. Doar pentru dezvoltare.
fn seed_time() -> Duration {
    match std::env::var("NOCTURA_SEED_SECONDS") {
        Ok(text) => match text.parse::<u64>() {
            Ok(seconds) => Duration::from_secs(seconds),
            Err(_) => SEED_TIME,
        },
        Err(_) => SEED_TIME,
    }
}
