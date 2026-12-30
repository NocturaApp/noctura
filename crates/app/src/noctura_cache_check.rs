//! Discul pentru filme, verificat din nou înainte de fiecare film. Un disc extern
//! scos din priză (sau care nu mai răspunde) după pornirea aplicației oprea
//! filmul fără niciun mesaj: motorul scria mai departe acolo. Acum motorul
//! pornește din nou în folderul obișnuit, iar Setările spun asta, ca la pornire.
//! Când discul revine, următorul film se descarcă iar pe el.
//!
//! Verificăm și la deschiderea detaliilor: „Redă” alege varianta după locul liber,
//! deci trebuie să știm dinainte pe ce disc ajunge filmul. La fel la intrarea în
//! Setări, care arată folderul folosit.

use gpui::Context;

use crate::cache_dir::{CacheDir, recheck};
use crate::net_state::start_torrents;
use crate::noctura::Noctura;

impl Noctura {
    pub(crate) fn recheck_films_folder(&mut self, cx: &mut Context<Self>) {
        if let Some(fresh) = recheck(&self.cache_dir) {
            self.move_films_folder(fresh, cx);
        }
    }

    /// Aceeași verificare, pe un fir de fundal: un disc adormit răspunde după câteva
    /// secunde și ar ține fereastra pe loc.
    pub(crate) fn recheck_films_folder_soon(&mut self, cx: &mut Context<Self>) {
        let now = self.cache_dir.clone();
        cx.spawn(async move |noctura, cx| {
            let before = now.path.clone();
            let checked = cx.background_executor().spawn(async move { recheck(&now) });
            let Some(fresh) = checked.await else {
                return;
            };
            let _ = noctura.update(cx, |noctura, cx| {
                // Un film pornit între timp a verificat deja singur; nu i-l oprim.
                if noctura.player.is_none() && noctura.cache_dir.path == before {
                    noctura.move_films_folder(fresh, cx);
                }
            });
        })
        .detach();
    }

    fn move_films_folder(&mut self, fresh: CacheDir, cx: &mut Context<Self>) {
        eprintln!(
            "noctura: folderul pentru filme s-a schimbat de la sine: {:?} → {:?}",
            self.cache_dir.path, fresh.path
        );
        if let Some(old) = self.torrents.take() {
            old.stop();
        }
        self.cache_dir = fresh;
        self.torrents = start_torrents(&self.cache_dir.path, &self.network);
        self.clean_cache(cx);
    }
}
