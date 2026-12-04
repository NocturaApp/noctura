//! Deschiderea paginii unui rând de pe Acasă (`row_page.rs`), ca parte din
//! `Noctura`: rândul se copiază și i se cer miniaturile tuturor titlurilor.

use gpui::{Context, Window};

use crate::noctura::{Noctura, Screen};

impl Noctura {
    pub fn open_row(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(shelf) = self.shelves.get(index) else {
            return;
        };
        let shelf = shelf.clone();
        self.fetch_card_thumbs(&shelf.more, cx);
        self.row_page = Some(shelf);
        self.go(Screen::Row, window, cx);
    }
}
