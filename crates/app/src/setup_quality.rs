//! Pasul „Calitatea”: ce caută „Redă” (`goal.rs`), cu avantajele și
//! dezavantajele fiecărei alegeri pe card, ca omul să aleagă știind ce primește.
//! Stă înainte de „Gata”; se poate schimba oricând din Setări → Redare.

use gpui::{Context, Div, ParentElement, Styled, div, px};

use crate::goal_cards::goal_cards;
use crate::noctura::Noctura;
use crate::setup_heading::step_heading;

/// Locul pasului în configurare (`setup.rs`).
pub const QUALITY_STEP: usize = 6;

pub fn quality_step(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    div()
        .max_w(px(640.))
        .flex()
        .flex_col()
        .gap(px(20.))
        .child(step_heading(
            QUALITY_STEP,
            "Calitatea",
            "Ce contează mai mult când apeși „Redă”: să pornească repede sau să arate cât mai bine?",
        ))
        .child(goal_cards(noctura, "setup-goal", cx))
}
