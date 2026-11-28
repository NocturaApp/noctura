//! Bucățile blocului de stare din fila Confidențialitate: cercul cu scutul și
//! butonul „Verifică din nou”. Separat de `settings_privacy.rs`, ca fila să rămână scurtă.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Styled, div, px, rgb,
    rgba,
};

use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::theme::TEXT;

pub fn badge(accent: u32) -> Div {
    // Culoarea accentului cu transparență 15%, ca fundal al cercului.
    let tint = (accent << 8) | 0x26;
    div()
        .size(px(56.))
        .flex_none()
        .rounded_full()
        .bg(rgba(tint))
        .flex()
        .items_center()
        .justify_center()
        .child(icon("settings-shield-check", 28., accent))
}

pub fn check_again(accent: u32, cx: &mut Context<Noctura>) -> gpui::Stateful<Div> {
    let check = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        noctura.settings.checks += 1;
        cx.notify();
    });
    div()
        .id("settings-check-again")
        .flex_none()
        .h(px(44.))
        .px(px(18.))
        .flex()
        .items_center()
        .rounded(px(8.))
        .border_1()
        .border_color(rgba((accent << 8) | 0x80))
        .text_size(px(14.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(TEXT))
        .cursor_pointer()
        .hover(|s| s.bg(rgba(0xFFFFFF0F)))
        .on_press(check)
        .child(tr("Verifică din nou"))
}
