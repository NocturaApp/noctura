//! Cârlig doar pentru dezvoltare, pentru „Lista mea”, când ecranul nu poate fi
//! privit: `SWELL_LIST=log` pune lista citită de pe disc în jurnal la pornire, iar
//! `SWELL_LIST=toggle` apasă și butonul + din detaliile deschise de `SWELL_DETAILS`
//! sau `SWELL_OPEN_FIRST=details`, ca la un click.

use gpui::Context;

use crate::swell::Swell;

impl Swell {
    pub fn log_list_from_env(&self) {
        if std::env::var("SWELL_LIST").is_ok() {
            self.log_list();
        }
    }

    /// Apelat după ce detaliile s-au încărcat (vezi `open_and_play`).
    pub fn toggle_list_from_env(&mut self, cx: &mut Context<Self>) {
        if std::env::var("SWELL_LIST").unwrap_or_default() != "toggle" {
            return;
        }
        self.toggle_in_list(cx);
        self.log_list();
    }

    fn log_list(&self) {
        eprintln!("swell: Lista mea are {} titluri:", self.my_list.len());
        for item in &self.my_list {
            eprintln!(
                "swell:   {} [{}] {:?} {:?}",
                item.name, item.id, item.origin, item.art
            );
        }
    }
}
