//! „Umple ecranul”: un film mai lat decât ecranul (2,39:1 pe un ecran 16:10) are
//! benzi negre sus și jos. Umplut, imaginea se mărește până dispar benzile, iar
//! din stânga și din dreapta se taie cât prisosește (`Video::set_fill`). Alegerea rămâne și pentru
//! filmele următoare (`Prefs::fill`), ca volumul.

use gpui::{Context, Div, Stateful};

use crate::lang::tr;
use crate::noctura::Noctura;
use crate::player::PlayerState;
use crate::player_buttons::player_button;

pub fn toggle_fill(state: &mut PlayerState) {
    use_fill(state, !state.fill);
}

/// La pornirea playerului, cu alegerea de data trecută, și la fiecare schimbare.
pub fn use_fill(state: &mut PlayerState, fill: bool) {
    state.fill = fill;
    if let Some(video) = &mut state.video {
        video.set_fill(fill);
    }
}

/// Butonul arată ce face la click: umple ecranul sau arată iar tot filmul.
pub fn fill_button(state: &PlayerState, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let (name, label) = match state.fill {
        true => ("player-fit", tr("Arată tot filmul (Z)")),
        false => ("player-fill", tr("Umple ecranul (Z)")),
    };
    player_button("player-fill", name, label.to_string(), 28., toggle_fill, cx)
}
