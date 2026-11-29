//! Ce face `Noctura` când sursele Internet Archive sunt oprite (`archive_off.rs`):
//! uită titlurile și albumele aduse deja, din memorie și din cache, ca să dispară
//! imediat, fără repornire. Căutările nu mai pornesc deloc (vezi apelurile lui
//! `archive_on`); pornite din nou, totul se cere iar la următoarea intrare pe ecran.

use gpui::Context;

use crate::archive_off::{
    ARCHIVE, ARCHIVE_IMAGES, drop_archive_cards, forget_archive_movies, is_archive, source_on,
};
use crate::noctura::Noctura;
use crate::photos::PhotosStatus;

impl Noctura {
    pub fn archive_on(&self) -> bool {
        source_on(&self.prefs.sources, ARCHIVE)
    }

    pub fn archive_images_on(&self) -> bool {
        source_on(&self.prefs.sources, ARCHIVE_IMAGES)
    }

    /// Din comutatorul din Setări. Filmele și serialele se cer din nou oricum
    /// (o sursă nouă poate aduce altele); archive.org oprit pleacă chiar acum.
    pub fn sources_switched(&mut self, cx: &mut Context<Self>) {
        self.forget_movies();
        self.forget_archive();
        self.forget_photos();
        self.refresh_shelves();
        self.pick_featured(cx);
    }

    /// Rândurile de pe Acasă (și cele din `home-rows.json`) le filtrează
    /// `refresh_shelves`; aici pleacă restul: Filme, căutarea și imaginea mare.
    pub fn forget_archive(&mut self) {
        if self.archive_on() {
            return;
        }
        forget_archive_movies(&mut self.movies);
        drop_archive_cards(&mut self.search.results);
        if self.featured.as_ref().is_some_and(|f| is_archive(&f.item)) {
            self.featured = None;
        }
        self.hero.asking.take_if(|asking| is_archive(&asking.item));
    }

    /// Fără sursa de imagini, ecranul Poze spune doar că e oprită. Pornită din nou,
    /// `Idle` face ca albumele să se ceară la prima intrare pe ecran.
    fn forget_photos(&mut self) {
        let status = match self.archive_images_on() {
            true if self.photos.status == PhotosStatus::Off => PhotosStatus::Idle,
            true => return,
            false => PhotosStatus::Off,
        };
        self.photos.albums.clear();
        self.photos.album = 0;
        self.photos.open = None;
        self.photos.status = status;
    }
}
