//! Partea de jos a ferestrei de detalii: anul, durata și descrierea de la
//! archive.org, apoi sursa care se redă, titluri din același rând și o notă.

use gpui::{Context, Div, ParentElement, Styled, div, px, relative, rgb};

use crate::details::DetailsState;
use crate::details_facts::details_facts;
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
        .child(similar(&state.related, cx))
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(TEXT_FAINT))
                .child(tr("Informații greșite? Alege alt titlu din căutare.")),
        )
}

fn overview(state: &DetailsState) -> Div {
    let d = &state.details;
    let (line, about) = match &d.meta {
        Some(meta) => (meta.line(), meta.about.clone()),
        // Fără metadate (fără internet, de exemplu) spunem de ce lipsește descrierea.
        None if d.loaded => (
            String::new(),
            tr("Detaliile nu s-au putut aduce acum. Titlul se poate reda oricum.").to_string(),
        ),
        None => (String::new(), String::new()),
    };
    let meta = div()
        .text_size(px(15.))
        .text_color(rgb(TEXT_MUTED))
        .child(line);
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
                .child(about),
        );

    let mut facts = div()
        .w(px(240.))
        .flex_none()
        .flex()
        .flex_col()
        .gap(px(10.))
        .text_size(px(14.));
    for (label, value) in details_facts(d) {
        facts = facts.child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(4.))
                .child(
                    div()
                        .text_color(rgb(TEXT_FAINT))
                        .child(format!("{}:", tr(label))),
                )
                .child(value),
        );
    }
    div().flex().gap(px(32.)).child(left).child(facts)
}
