//! Perechea 👍 / 👎 de lângă „Lista mea”, în fereastra de detalii. Butonul aprins
//! e portocaliu, ca „Păstrează pe disc”; apăsarea îl animă ca pe celelalte
//! (`details_toggle.rs`).

use gpui::{ClickEvent, Context, Div, ParentElement, Styled, div, px};

use crate::details::DetailsState;
use crate::details_toggle::round_toggle;
use crate::focus_press::OnPress;
use crate::noctura::Noctura;
use crate::theme::{ACCENT, TEXT};
use crate::thumb::Thumb;

pub fn thumbs(state: &DetailsState, cx: &mut Context<Noctura>) -> Div {
    let up_on = state.thumb == Thumb::Up;
    let down_on = state.thumb == Thumb::Down;
    let up = round_toggle(
        "toggle-thumb-up",
        "thumb-up",
        color(up_on),
        up_on,
        state.up_turn,
    )
    .on_press(cx.listener(|noctura, _: &ClickEvent, _, cx| noctura.rate_details(Thumb::Up, cx)));
    let down = round_toggle(
        "toggle-thumb-down",
        "thumb-down",
        color(down_on),
        down_on,
        state.down_turn,
    )
    .on_press(cx.listener(|noctura, _: &ClickEvent, _, cx| noctura.rate_details(Thumb::Down, cx)));
    div().flex().gap(px(12.)).child(up).child(down)
}

fn color(on: bool) -> u32 {
    match on {
        true => ACCENT,
        false => TEXT,
    }
}
