//! Cardul din mijlocul ferestrei cât se actualizează aplicația: versiunea nouă,
//! bara de progres cu MB și procent, apoi „Se instalează…”. Dacă n-a mers, spune
//! asta și trimite la pagina release-ului. Starea e în `update_state.rs`; cardul
//! se deschide din pastila de sus (`top_nav_update.rs`).

use gpui::{Context, Deferred, FontWeight, ParentElement, Styled, Window, div, px, rgb, rgba};

use crate::anim::{fade, fade_up};
use crate::icon::app_icon;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::overlay::{backdrop, window_layer};
use crate::theme::{ACCENT, SURFACE};
use crate::update_card_parts::{failure, progress};
use crate::update_state::UpdateStep;

pub fn update_layer(
    noctura: &Noctura,
    window: &Window,
    cx: &mut Context<Noctura>,
) -> Option<Deferred> {
    let new = noctura.new_version.as_ref()?;
    if !new.card {
        return None;
    }
    let body = match new.step {
        UpdateStep::Failed => failure(new, cx),
        _ => progress(new, cx),
    };
    let kicker = div()
        .mt(px(18.))
        .text_size(px(12.))
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(ACCENT))
        .child(tr("Actualizare").to_uppercase());
    let title = div()
        .mt(px(6.))
        .text_size(px(26.))
        .font_weight(FontWeight::BOLD)
        .child(format!("Noctura {}", new.release.version));
    let panel = div()
        .w(px(440.))
        .p(px(32.))
        .rounded(px(18.))
        .bg(rgb(SURFACE))
        .border_1()
        .border_color(rgba(0xFFFFFF14))
        .shadow_2xl()
        .flex()
        .flex_col()
        .items_center()
        .text_center()
        .child(app_icon(64.))
        .child(kicker)
        .child(title)
        .child(body);
    // Modal: fundalul oprește click-urile, iar cardul urcă în locul lui peste el.
    let layer = backdrop(window, 0x070A12D9)
        .flex()
        .items_center()
        .justify_center()
        .child(fade_up("update-card", 24., panel));
    Some(window_layer(
        5,
        div().child(fade("update-backdrop", 220, layer)),
    ))
}
