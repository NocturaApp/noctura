//! Un rând din lista de variante: calitatea ca etichetă și fișierul pe primul
//! rând, apoi seederii, mărimea, sursa și limbile mărunt dedesubt, iar în dreapta
//! add-on-ul. Textul vine desfăcut din `version_look.rs`; așa rândul nu mai e un
//! șir lung cu emoji, greu de citit dintr-o privire.

use gpui::{Div, FontWeight, ParentElement, Styled, div, px, rgb};

use crate::details_stream_facts::{addon_name, facts};
use crate::theme::TEXT;
use crate::version_look::look;
use crate::versions::Version;

const BADGE: u32 = 0x2E3A57;

/// `color` e mai stins la variantele care nu se pot reda aici.
pub fn row_text(version: &Version, chosen: bool, color: u32) -> Div {
    let parts = look(&version.label, &version.addon);
    let mut top = div().flex().items_center().gap(px(8.));
    if !parts.quality.is_empty() {
        top = top.child(
            div()
                .flex_none()
                .px(px(8.))
                .py(px(2.))
                .rounded(px(6.))
                .bg(rgb(BADGE))
                .text_size(px(12.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(TEXT))
                .child(parts.quality.clone()),
        );
    }
    top = top.child(
        div()
            .flex_1()
            .min_w(px(0.))
            .truncate()
            .child(parts.file.clone()),
    );
    div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .items_center()
        .gap(px(16.))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(4.))
                .text_size(px(14.))
                .text_color(rgb(color))
                .child(top)
                .child(facts(&parts)),
        )
        .child(addon_name(version, chosen))
}
