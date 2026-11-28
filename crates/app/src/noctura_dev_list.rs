//! Cârlig doar pentru dezvoltare, pentru „Lista mea”, când ecranul nu poate fi
//! privit: `NOCTURA_LIST=log` pune lista citită de pe disc în jurnal la pornire, iar
//! `NOCTURA_LIST=toggle` apasă și butonul + din detaliile deschise de `NOCTURA_DETAILS`
//! sau `NOCTURA_OPEN_FIRST=details`, ca la un click.

use gpui::Context;

use crate::noctura::Noctura;

impl Noctura {
    pub fn log_list_from_env(&self) {
        if std::env::var("NOCTURA_LIST").is_ok() {
            self.log_list();
        }
    }

    /// Apelat după ce detaliile s-au încărcat (vezi `open_and_play`).
    pub fn toggle_list_from_env(&mut self, cx: &mut Context<Self>) {
        if std::env::var("NOCTURA_LIST").unwrap_or_default() != "toggle" {
            return;
        }
        self.toggle_in_list(cx);
        self.log_list();
    }

    fn log_list(&self) {
        eprintln!("noctura: Lista mea are {} titluri:", self.my_list.len());
        for item in &self.my_list {
            eprintln!(
                "noctura:   {} [{}] {:?} {:?}",
                item.name, item.id, item.origin, item.art
            );
        }
    }
}
