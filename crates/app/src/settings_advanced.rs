//! Panoul „Avansat” de pe fila Confidențialitate: DHT, PEX, descoperire locală,
//! UPnP și criptarea. E închis implicit, pentru că valorile implicite sunt deja
//! cele sigure; aici sunt doar antetul care se deschide și săgeata lui.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, ClickEvent, Context, Div, FontWeight, InteractiveElement,
    IntoElement, ParentElement, Styled, Transformation, div, ease_out_quint, percentage, px, rgb,
};

use crate::anim::fade_up;
use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::settings_parts::NOTE;
use crate::settings_toggles::advanced_panel;
use crate::theme::{SURFACE, TEXT};

pub fn advanced(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let state = &noctura.settings;
    let toggle = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        let state = &mut noctura.settings;
        state.advanced_open = !state.advanced_open;
        state.advanced_turns += 1;
        cx.notify();
    });
    let header = div()
        .id("settings-advanced")
        .px(px(20.))
        .py(px(18.))
        .flex()
        .items_center()
        .gap(px(12.))
        .cursor_pointer()
        .on_press(toggle)
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::BOLD)
                .child(tr("Avansat")),
        )
        .child(
            div()
                .text_size(px(14.))
                .text_color(rgb(NOTE))
                .child(tr("DHT, PEX, UPnP, criptare")),
        )
        .child(div().flex_1())
        .child(chevron(state.advanced_open, state.advanced_turns));
    let frame = div()
        .flex()
        .flex_col()
        .rounded(px(12.))
        .bg(rgb(SURFACE))
        .overflow_hidden()
        .child(header);
    match state.advanced_open {
        true => frame.child(fade_up(
            ("settings-advanced-panel", state.advanced_turns),
            10.,
            advanced_panel(noctura, cx),
        )),
        false => frame,
    }
}

/// Săgeata se întoarce cu fața în sus când panoul e deschis. La prima afișare
/// (`turns` zero) stă pe loc, ca să nu se rotească fără să fi apăsat cineva.
fn chevron(open: bool, turns: usize) -> AnyElement {
    let end = match open {
        true => 0.5,
        false => 0.,
    };
    let start = match turns {
        0 => end,
        _ => 0.5 - end,
    };
    let animation = Animation::new(Duration::from_millis(260)).with_easing(ease_out_quint());
    icon("chevron-down", 18., TEXT)
        .with_animation(("settings-chevron", turns), animation, move |svg, t| {
            let turn = start + (end - start) * t;
            svg.with_transformation(Transformation::rotate(percentage(turn)))
        })
        .into_any_element()
}
