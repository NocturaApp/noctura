//! Cardurile așezate pe mai multe rânduri, cât încap în lățimea ferestrei.
//! Apar unul după altul, de la stânga la dreapta, la intrarea pe ecran.

use gpui::{Div, ParentElement, Stateful, Styled, div, px};

use crate::anim::fade_up_after;

/// `key` deosebește grilele între ele (și între vizite), ca animația să pornească din nou.
pub fn grid(key: usize, cards: Vec<Stateful<Div>>) -> Div {
    let mut el = div().flex().flex_wrap().gap_x(px(16.)).gap_y(px(28.));
    for (index, card) in cards.into_iter().enumerate() {
        // Întârzierea crește puțin cu fiecare card, dar nu peste o jumătate de secundă.
        let delay = (index as u64 * 35).min(500);
        el = el.child(fade_up_after(
            ("grid-card", key * 1000 + index),
            delay,
            div().child(card),
        ));
    }
    el
}
