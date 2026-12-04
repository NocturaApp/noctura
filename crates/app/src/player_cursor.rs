//! Ascunde cursorul mouse-ului odată cu comenzile playerului, ca în orice player:
//! cât filmul rulează și mouse-ul stă, pe ecran rămâne doar filmul. La prima
//! mișcare comenzile reapar (`player_idle.rs`), iar stratul acesta dispare cu ele.

use gpui::{CursorStyle, Div, Styled, div};

use crate::player::PlayerState;

/// Un strat gol peste tot playerul, pus ultimul, ca stilul lui de cursor să câștige
/// și peste butoanele ascunse (acolo cursorul ar fi fost mâna de click). Nu
/// ascultă click-uri, deci click-ul ajunge mai departe la film, ca până acum.
pub fn cursor_hider(state: &PlayerState) -> Option<Div> {
    if state.controls_opacity() > 0. {
        return None;
    }
    Some(div().absolute().size_full().cursor(CursorStyle::None))
}
