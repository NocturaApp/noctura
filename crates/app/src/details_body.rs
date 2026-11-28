//! Partea de jos a ferestrei de detalii: anul, durata și descrierea, apoi
//! versiunea care se redă, titluri asemănătoare și o notă la final.

use gpui::{Context, Div, FontWeight, ParentElement, Styled, div, px, relative, rgb, rgba};

use crate::details::DetailsState;
use crate::details_similar::similar;
use crate::details_versions::versions;
use crate::lang::tr;
use crate::layout;
use crate::swell::Swell;
use crate::theme::{TEXT_MUTED, TEXT_ON_ART};

/// Gri mai stins, pentru etichete („Regie:”) și note.
const TEXT_FAINT: u32 = 0x8A93AA;

pub fn body(state: &DetailsState, cx: &mut Context<Swell>) -> Div {
    div()
        .pt(px(8.))
        .px(px(layout::side()))
        .pb(px(40.))
        .flex()
        .flex_col()
        .gap(px(32.))
        .child(overview(state))
        .child(versions(state, cx))
        .child(similar(state.details.name, cx))
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(TEXT_FAINT))
                .child(tr("Informații greșite? Alege alt titlu din căutare.")),
        )
}

fn overview(state: &DetailsState) -> Div {
    let d = &state.details;
    let mut meta = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .text_size(px(15.))
        .text_color(rgb(TEXT_MUTED))
        .child(tr(d.meta));
    for label in ["HD", "5.1", "CC"] {
        meta = meta.child(badge(label));
    }
    // Descrierea ia tot spațiul rămas, iar lista din dreapta are lățime fixă.
    // `min_w(0)` lasă coloana să fie mai îngustă decât textul pe un singur rând;
    // altfel flexbox o lățește cât tot textul și acesta iese din fereastră.
    let left = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(meta)
        .child(
            div()
                .text_size(px(17.))
                .line_height(relative(1.6))
                .text_color(rgb(TEXT_ON_ART))
                .child(tr(d.about)),
        );

    let mut facts = div()
        .w(px(240.))
        .flex_none()
        .flex()
        .flex_col()
        .gap(px(10.))
        .text_size(px(14.));
    for (label, value) in &d.facts {
        facts = facts.child(
            div()
                .flex()
                .gap(px(4.))
                .child(
                    div()
                        .text_color(rgb(TEXT_FAINT))
                        .child(format!("{}:", tr(label))),
                )
                .child(tr(value)),
        );
    }
    div().flex().gap(px(32.)).child(left).child(facts)
}

fn badge(label: &'static str) -> Div {
    div()
        .px(px(6.))
        .rounded(px(4.))
        .border_1()
        .border_color(rgba(0xFFFFFF66))
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(label)
}
