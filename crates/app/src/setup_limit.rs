//! Rândul cu limita de spațiu din pasul „Stocare”: butoane „−” și „+” în pași
//! de 5 GB și o bară care arată limita față de maximul permis aici.
//! Un glisor ar cere mult cod în GPUI; două butoane ajung pentru o alegere rară.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px, relative, rgb, rgba,
};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::theme::{ACCENT, SURFACE, TEXT_MUTED};

const STEP_GB: u32 = 5;
const MIN_GB: u32 = 5;
const MAX_GB: u32 = 200;

pub fn limit_row(limit: u32, cx: &mut Context<Noctura>) -> Div {
    let less = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        let limit = noctura.prefs.cache_limit;
        noctura.prefs.cache_limit = limit.saturating_sub(STEP_GB).max(MIN_GB);
        cx.notify();
    });
    let more = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        noctura.prefs.cache_limit = (noctura.prefs.cache_limit + STEP_GB).min(MAX_GB);
        cx.notify();
    });
    let share = limit as f32 / MAX_GB as f32;
    let bar = div()
        .flex_1()
        .h(px(6.))
        .rounded_full()
        .bg(rgba(0xFFFFFF1F))
        .child(
            div()
                .h_full()
                .w(relative(share))
                .rounded_full()
                .bg(rgb(ACCENT)),
        );

    div()
        .ml(px(36.))
        .px(px(20.))
        .py(px(14.))
        .flex()
        .items_center()
        .gap(px(14.))
        .rounded(px(12.))
        .bg(rgb(SURFACE))
        .child(
            div()
                .text_size(px(14.))
                .text_color(rgb(TEXT_MUTED))
                .child(tr("Limita")),
        )
        .child(bar)
        .child(step_button("setup-limit-less", "−").on_press(less))
        .child(
            div()
                .w(px(72.))
                .flex()
                .justify_center()
                .text_size(px(18.))
                .font_weight(FontWeight::BOLD)
                .child(format!("{limit} GB")),
        )
        .child(step_button("setup-limit-more", "+").on_press(more))
}

fn step_button(id: &'static str, label: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .size(px(40.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(rgba(0x5E678266))
        .hover(|s| s.bg(rgba(0x5E678299)))
        .text_size(px(20.))
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .child(label)
}
