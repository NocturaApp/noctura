//! „Elimină” din „Sursele tale”: o sursă sau un add-on adăugat de om iese de tot,
//! nu doar se oprește. Rândul dispare din listă (deci și din `sources_added` la
//! următoarea salvare a lui `prefs.json`), iar manifestul din `addons/` se șterge.
//! Sursele care vin cu Noctura n-au link și nu se pot elimina, doar opri.

use gpui::Context;

use crate::addons_disk::remove_addon_file;
use crate::noctura::Noctura;

impl Noctura {
    pub fn remove_source(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(source) = self.prefs.sources.get(index) else {
            return;
        };
        let link = source.link;
        if link.is_empty() {
            return;
        }
        eprintln!("noctura: elimin sursa {} ({link})", source.name);
        self.prefs.sources.remove(index);
        self.addons.retain(|addon| addon.link != link);
        remove_addon_file(link);
        self.forget_movies();
        // Salvăm acum, nu peste două secunde: o cădere n-ar trebui s-o aducă înapoi.
        self.prefs.save_if_changed();
        cx.notify();
    }
}
