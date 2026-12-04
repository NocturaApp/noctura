//! Discul pentru filme, verificat din nou înainte de fiecare film. Un disc extern
//! scos din priză (sau care nu mai răspunde) după pornirea aplicației oprea
//! filmul fără niciun mesaj: motorul scria mai departe acolo. Acum motorul
//! pornește din nou în folderul obișnuit, iar Setările spun asta, ca la pornire.
//! Când discul revine, următorul film se descarcă iar pe el.

use crate::cache_dir::recheck;
use crate::net_state::start_torrents;
use crate::noctura::Noctura;

impl Noctura {
    pub(crate) fn recheck_films_folder(&mut self) {
        let Some(fresh) = recheck(&self.cache_dir) else {
            return;
        };
        eprintln!(
            "noctura: folderul pentru filme s-a schimbat de la sine: {:?} → {:?}",
            self.cache_dir.path, fresh.path
        );
        if let Some(old) = self.torrents.take() {
            old.stop();
        }
        self.cache_dir = fresh;
        self.torrents = start_torrents(&self.cache_dir.path, &self.network);
        self.clean_cache();
    }
}
