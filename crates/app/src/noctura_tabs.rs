//! Filele de sus (și Cmd+1…3, meniul „Mergi”) ca parte din `Noctura`. Un clic pe
//! Acasă, Filme sau Seriale e ca un „refresh” la Netflix: altă alegere pentru
//! imaginea mare, alte categorii și altă ordine a titlurilor. Întoarcerea din
//! player sau din detalii trece pe lângă, prin `go`, și nu schimbă nimic.

use gpui::{Context, Window};

use crate::home_seed::new_seed;
use crate::noctura::{Noctura, Screen};

impl Noctura {
    pub fn open_tab(&mut self, screen: Screen, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(screen, Screen::Home | Screen::Movies | Screen::Series) {
            self.reshuffle(cx);
        }
        self.go(screen, window, cx);
    }

    /// Alt `seed` pentru tot ce se rotește; categoriile noi de la Cinemeta vin în
    /// câteva clipe (`noctura_discover.rs`), iar până atunci se amestecă cele știute.
    fn reshuffle(&mut self, cx: &mut Context<Self>) {
        let seed = new_seed();
        self.home_seed = seed;
        self.movies.seed = seed;
        self.hero.fresh = true;
        self.hero.tried.clear();
        self.refresh_shelves();
        self.fetch_shelf_thumbs(cx);
        self.discover(cx);
    }
}
