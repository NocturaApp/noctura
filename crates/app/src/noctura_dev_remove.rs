//! Cârlig doar pentru dezvoltare: `NOCTURA_REMOVE_SOURCE=<link>` apasă la pornire
//! „Elimină” pe rândul din „Sursele tale” cu acest link, ca eliminarea să poată fi
//! verificată în jurnal și pe disc cu ecranul blocat.

use gpui::Context;

use crate::noctura::Noctura;

impl Noctura {
    pub fn remove_from_env(&mut self, cx: &mut Context<Self>) {
        let link = std::env::var("NOCTURA_REMOVE_SOURCE").unwrap_or_default();
        if link.trim().is_empty() {
            return;
        }
        for (index, source) in self.prefs.sources.iter().enumerate() {
            if source.link == link.trim() {
                self.remove_source(index, cx);
                eprintln!(
                    "noctura: NOCTURA_REMOVE_SOURCE, rămân {} add-on-uri",
                    self.addons.len()
                );
                return;
            }
        }
        eprintln!("noctura: NOCTURA_REMOVE_SOURCE, nicio sursă cu linkul {link}");
    }
}
