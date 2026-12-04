//! Butoanele mici ale modului Pro: rândul cu nume, „− valoare +” pentru numere
//! și pastilele pornit/oprit (aldin, cursiv, casetă). Fiecare schimbare se vede
//! pe loc în previzualizare și în filmul care rulează (`restyle_subtitles`).

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, Stateful,
    Styled, div, px, rgb,
};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::settings_parts::RING;
use crate::subs_pro_parts::Num;
use crate::theme::{ACCENT, SURFACE, TEXT, TEXT_MUTED};

/// Numele reglajului în stânga, butoanele lui în dreapta.
pub fn pro_row(name: &'static str, controls: impl IntoElement) -> Div {
    div()
        .flex()
        .items_center()
        .flex_wrap()
        .gap(px(10.))
        .child(
            div()
                .w(px(170.))
                .flex_none()
                .text_size(px(15.))
                .text_color(rgb(TEXT_MUTED))
                .child(tr(name)),
        )
        .child(controls)
}

pub fn stepper(num: Num, noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let (_, _, step) = num.range();
    let value = num.shown(&noctura.prefs.subs_pro);
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(step_button(num, "−", -step, cx))
        .child(
            div()
                .w(px(64.))
                .text_center()
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(value),
        )
        .child(step_button(num, "+", step, cx))
}

fn step_button(num: Num, sign: &'static str, by: f32, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let press = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
        let pro = &mut noctura.prefs.subs_pro;
        num.set(pro, num.get(pro) + by);
        noctura.restyle_subtitles();
        cx.notify();
    });
    let id = format!("subs-pro-{}-{sign}", num as usize);
    square(id).on_press(press).child(sign)
}

/// O pastilă care se aprinde; `flip` schimbă reglajul ei.
pub fn toggle(
    id: &'static str,
    label: &'static str,
    on: bool,
    flip: fn(&mut Noctura),
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let press = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
        flip(noctura);
        noctura.restyle_subtitles();
        cx.notify();
    });
    let ring = match on {
        true => ACCENT,
        false => RING,
    };
    div()
        .id(id)
        .px(px(16.))
        .py(px(7.))
        .rounded(px(8.))
        .border_2()
        .border_color(rgb(ring))
        .bg(rgb(SURFACE))
        .text_size(px(14.))
        .text_color(rgb(TEXT))
        .cursor_pointer()
        .on_press(press)
        .child(tr(label))
}

fn square(id: String) -> Stateful<Div> {
    div()
        .id(gpui::SharedString::from(id))
        .size(px(34.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.))
        .border_2()
        .border_color(rgb(RING))
        .bg(rgb(SURFACE))
        .text_size(px(18.))
        .cursor_pointer()
        .hover(|s| s.border_color(rgb(ACCENT)))
}
