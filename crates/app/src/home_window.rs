//! Ce se desenează pe Acasă: doar rândurile din jurul ecranului și, în fiecare
//! rând, doar cardurile din jurul părții vizibile; restul e loc gol de aceeași
//! mărime. Cu vreo 20 de rânduri a câte zeci de carduri, GPUI așeza și desena
//! mii de elemente la fiecare cadru de derulare, deși se vedeau cam 15 carduri.
//!
//! Locul unui rând în pagină îl aflăm abia la desen, deci îl ținem minte din
//! cadrul trecut. Cât e derulată pagina sau rândul știm proaspăt, din
//! `ScrollHandle`, așa că jumătatea de ecran de rezervă e doar pentru siguranță.

use std::cell::RefCell;
use std::collections::HashMap;

use gpui::{App, Bounds, Canvas, Div, Pixels, Styled, Window, canvas, div, px};

use crate::focus_scroll::scroll_offset;
use crate::layout;

/// Un card (300 px) plus spațiul dintre carduri (`card.rs`, `row.rs`).
const CARD_STEP: f32 = 310.;
const CARD_HEIGHT: f32 = 169.;

thread_local! {
    /// Pentru fiecare rând: sus-ul lui în pagină (fără derulare) și înălțimea.
    static ROWS: RefCell<HashMap<usize, (f32, f32)>> = RefCell::new(HashMap::new());
}

/// Dacă rândul `index` e destul de aproape de ecran ca să-i desenăm cardurile.
/// Un rând încă nemăsurat apare întâi gol: îl măsoară pânza lui, iar cadrul
/// următor îi desenează cardurile, dacă se vede. Desenate toate dintr-odată,
/// la deschiderea aplicației, textele lor se așezau 15-30 ms într-un singur cadru.
pub fn row_near(index: usize) -> bool {
    let page = scroll_offset("home").1;
    match ROWS.with_borrow(|rows| rows.get(&index).copied()) {
        Some((top, height)) => near(top + page, height),
        None => false,
    }
}

fn near(screen_top: f32, height: f32) -> bool {
    let spare = layout::height() / 2.;
    screen_top < layout::height() + spare && screen_top + height > -spare
}

/// Pânza invizibilă peste rând care îi notează locul. Dacă rândul s-a mutat
/// (s-au încărcat rânduri noi deasupra), mai cerem un cadru, cu locul corect.
pub fn row_watcher(index: usize, drawn: bool) -> Canvas<()> {
    let note = move |bounds: Bounds<Pixels>, window: &mut Window, _: &mut App| {
        let screen_top = f32::from(bounds.origin.y);
        let height = f32::from(bounds.size.height);
        let page = scroll_offset("home").1;
        ROWS.with_borrow_mut(|rows| rows.insert(index, (screen_top - page, height)));
        if near(screen_top, height) != drawn {
            window.refresh();
        }
    };
    canvas(note, |_, _, _, _| {})
}

/// Cardurile de desenat din rândul `index`, de la `first` până înainte de `end`.
/// Se cheamă după ce rândul și-a creat zona derulabilă, ca să-i știm poziția.
pub fn cards_to_draw(index: usize, cards: usize) -> (usize, usize) {
    if !row_near(index) {
        return (0, 0);
    }
    let shift = -scroll_offset(("row", index)).0 - layout::side();
    let spare = layout::width() / 2.;
    let first = ((shift - spare) / CARD_STEP).floor().max(0.) as usize;
    let end = ((shift + layout::width() + spare) / CARD_STEP)
        .ceil()
        .max(0.) as usize;
    (first.min(cards), end.min(cards))
}

/// Locul gol cât `cards` carduri, cu spațiile dintre ele.
pub fn space_for(cards: usize) -> Div {
    div()
        .flex_none()
        .w(px(cards as f32 * CARD_STEP - 10.))
        .h(px(CARD_HEIGHT))
}
