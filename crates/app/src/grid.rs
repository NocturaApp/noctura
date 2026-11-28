//! Cardurile așezate pe mai multe rânduri, cât încap în lățimea ferestrei.
//! Apar unul după altul, de la stânga la dreapta, la intrarea pe ecran.

use gpui::{Div, ParentElement, Stateful, Styled, div, px};

use crate::anim::fade_up_after;
use crate::layout;

/// Lățimea cea mai mică a unui card și spațiul dintre carduri pe orizontală.
const MIN_CARD: f32 = 300.;
const GAP: f32 = 16.;

/// `key` deosebește grilele între ele (și între vizite), ca animația să pornească din nou.
pub fn grid(key: usize, cards: Vec<Stateful<Div>>) -> Div {
    let width = card_width();
    let mut el = div().flex().flex_wrap().gap_x(px(GAP)).gap_y(px(28.));
    for (index, card) in cards.into_iter().enumerate() {
        // Întârzierea crește puțin cu fiecare card, dar nu peste o jumătate de secundă.
        let delay = (index as u64 * 35).min(500);
        // Cardul vine cu 300×169; aici primește lățimea grilei, tot 16:9.
        let card = card.w(px(width)).h(px(width * 9. / 16.));
        el = el.child(fade_up_after(
            ("grid-card", key * 1000 + index),
            delay,
            div().child(card),
        ));
    }
    el
}

/// Cu carduri fixe de 300 px rămânea un gol în dreapta rândului. Încap atâtea
/// coloane câte permite fereastra, iar cardurile se lățesc ca să umple tot rândul.
fn card_width() -> f32 {
    let room = layout::width() - 2. * layout::side();
    let columns = ((room + GAP) / (MIN_CARD + GAP)).floor().max(1.);
    // Rotunjit în jos, ca o fracțiune de pixel să nu mute ultimul card pe rândul următor.
    ((room - GAP * (columns - 1.)) / columns).floor()
}
