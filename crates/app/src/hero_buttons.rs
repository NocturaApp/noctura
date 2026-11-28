//! Butoanele „Redă” și „Mai multe” din imaginea mare și bara „Ai rămas la …”.
//! Separate de `hero.rs`, ca fiecare fișier să rămână scurt.

use gpui::{
    Div, FontWeight, InteractiveElement, ParentElement, Styled, div, px, relative, rgb, rgba,
};

use crate::catalog::Watched;
use crate::icon::icon;
use crate::lang::tr;
use crate::theme::{ACCENT, BG, TEXT, TEXT_MUTED};

pub fn play_button() -> Div {
    button("play", "Redă", 26., BG)
        .bg(rgb(TEXT))
        .text_color(rgb(BG))
        .font_weight(FontWeight::BOLD)
        .hover(|s| s.bg(rgb(0xE6E6E6)))
}

pub fn more_button() -> Div {
    button("info", "Mai multe", 24., TEXT)
        .bg(rgba(0x5E678266))
        .font_weight(FontWeight::SEMIBOLD)
        .hover(|s| s.bg(rgba(0x5E678299)))
}

/// Forma comună a celor două butoane; fundalul îl pune fiecare.
fn button(icon_name: &str, label: &'static str, icon_size: f32, color: u32) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .h(px(56.))
        .pl(px(22.))
        .pr(px(28.))
        .rounded(px(8.))
        .text_size(px(18.))
        .cursor_pointer()
        .child(icon(icon_name, icon_size, color))
        .child(tr(label))
}

/// Doar pentru un titlu început; altfel `hero.rs` nu pune bara deloc.
pub fn resume_bar(watched: Watched) -> Div {
    let track = div()
        .w(px(160.))
        .h(px(4.))
        .rounded_full()
        .bg(rgba(0xFFFFFF40))
        .child(
            div()
                .h_full()
                .w(relative(watched.progress))
                .rounded_full()
                .bg(rgb(ACCENT)),
        );
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .text_size(px(14.))
        .text_color(rgb(TEXT_MUTED))
        .child(track)
        .child(watched.stopped_at())
}
