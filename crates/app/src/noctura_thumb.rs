//! Butoanele 👍 / 👎 din fereastra de detalii, ca parte din `Noctura`: nota intră
//! în gusturi (`thumb.rs`), titlul își dă trăsăturile profilului, iar gusturile se
//! salvează. Rândurile de pe Acasă se reordonează la următoarea reîmprospătare,
//! nu sub ochii omului.

use gpui::Context;

use crate::noctura::Noctura;
use crate::taste::now_secs;
use crate::thumb::{Thumb, after_press};

impl Noctura {
    pub fn rate_details(&mut self, pressed: Thumb, cx: &mut Context<Self>) {
        let Some(state) = self.details.as_mut() else {
            return;
        };
        let item = state.details.item.clone();
        state.thumb = after_press(state.thumb, pressed);
        // Doar butonul apăsat pornește animația din nou.
        match pressed {
            Thumb::Down => state.down_turn += 1,
            _ => state.up_turn += 1,
        }
        let thumb = state.thumb;
        self.taste.rate(&item.id, &item.name, thumb, now_secs());
        self.learn_film(&item);
        self.save_taste_soon();
        cx.notify();
    }
}
