//! Bara de sus și cea de jos a configurării: logo-ul, punctele cu pașii și
//! butoanele „Înapoi” / „Continuă”. Tot aici se schimbă pasul și se încheie
//! configurarea, ca un pas să nu aibă nevoie să știe de ceilalți.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, ClickEvent, Context, Div, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Styled, Window, div, ease_out_quint, px, rgb, rgba,
};

use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::setup::{STEPS, SetupState, mark_done};
use crate::setup_buttons::{ghost_button, primary_button};
use crate::setup_taste::TASTE_STEP;
use crate::swell::{Screen, Swell};
use crate::theme::{ACCENT, TEXT, TEXT_MUTED};

pub fn go_step(swell: &mut Swell, step: usize, cx: &mut Context<Swell>) {
    swell.setup.from = swell.setup.step;
    swell.setup.step = step;
    swell.setup.turn += 1;
    if step == TASTE_STEP {
        swell.prepare_taste_step(cx);
    }
    cx.notify();
}

/// „Intră în Swell”: ține minte că s-a terminat și pregătește pasul 0, pentru
/// cazul în care configurarea e refăcută din meniul profilului.
fn finish(swell: &mut Swell, window: &mut Window, cx: &mut Context<Swell>) {
    mark_done();
    swell.setup.from = 0;
    swell.setup.step = 0;
    swell.setup.turn += 1;
    swell.go(Screen::Home, window, cx);
}

/// Logo-ul mic în stânga. Marginea de 96 px lasă loc butoanelor macOS.
pub fn top_bar(state: &SetupState) -> Div {
    let bar = div()
        .h(px(crate::layout::pick(84., 64.)))
        .flex_none()
        .pl(px(96.))
        .flex()
        .items_center();
    // Pe primul pas logo-ul mare e chiar în mijlocul ecranului.
    if state.step == 0 {
        return bar;
    }
    bar.gap(px(10.)).child(icon("logo", 26., ACCENT)).child(
        div()
            .text_size(px(22.))
            .font_weight(FontWeight::BOLD)
            .child("Swell"),
    )
}

pub fn footer(state: &SetupState, cx: &mut Context<Swell>) -> Div {
    let bar = div()
        .h(px(104.))
        .flex_none()
        .px(px(96.))
        .flex()
        .items_center()
        .gap(px(16.));
    if state.step == 0 {
        return bar;
    }
    let step = state.step;
    let back = ghost_button("Înapoi")
        .id("setup-back")
        .on_press(cx.listener(move |swell, _: &ClickEvent, _, cx| go_step(swell, step - 1, cx)));
    let next = match step + 1 < STEPS {
        true => primary_button("Continuă")
            .child(icon("setup-arrow", 20., TEXT))
            .id("setup-next")
            .on_press(
                cx.listener(move |swell, _: &ClickEvent, _, cx| go_step(swell, step + 1, cx)),
            ),
        false => primary_button("Intră în Swell")
            .child(icon("play", 20., TEXT))
            .id("setup-finish")
            .on_press(cx.listener(|swell, _: &ClickEvent, window, cx| finish(swell, window, cx))),
    };
    bar.child(dots(state))
        .child(div().flex_1())
        .child(back)
        .child(next)
}

/// Câte un punct pe pas; cel curent se lungește într-o pastilă coral.
fn dots(state: &SetupState) -> Div {
    let mut row = div().flex().items_center().gap(px(8.));
    for i in 0..STEPS {
        let dot = div().h(px(8.)).w(px(8.)).rounded_full();
        if i == state.step {
            row = row.child(growing(dot.bg(rgb(ACCENT)), state.turn));
            continue;
        }
        let color = match i < state.step {
            true => rgba(0xFF7A5999),
            false => rgba(0x4A536BFF),
        };
        row = row.child(dot.bg(color));
    }
    row.child(
        div()
            .ml(px(8.))
            .text_size(px(14.))
            .text_color(rgb(TEXT_MUTED))
            .child(
                tr("Pasul {pas} din {total}")
                    .replace("{pas}", &(state.step + 1).to_string())
                    .replace("{total}", &STEPS.to_string()),
            ),
    )
}

fn growing(dot: Div, turn: usize) -> impl IntoElement {
    let animation = Animation::new(Duration::from_millis(420)).with_easing(ease_out_quint());
    dot.with_animation(("setup-dot", turn), animation, |el, t| {
        el.w(px(8. + 24. * t))
    })
}
