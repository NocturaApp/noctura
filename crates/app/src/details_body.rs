//! Partea de jos a ferestrei de detalii: anul, durata și descrierea de la
//! archive.org, apoi sursa care se redă, titluri din același rând și o notă.

use gpui::{Context, Div, ParentElement, Styled, div, px, relative, rgb};

use crate::details::{DetailsState, dialog_width};
use crate::details_facts::details_facts;
use crate::details_similar::similar;
use crate::details_versions::versions;
use crate::lang::tr;
use crate::layout;
use crate::noctura::Noctura;
use crate::rating_badge::rating_line;
use crate::theme::{TEXT_MUTED, TEXT_ON_ART};
use crate::title_meta::meta_line;

/// Gri mai stins, pentru etichete („Regie:”) și note.
const TEXT_FAINT: u32 = 0x8A93AA;

pub fn body(state: &DetailsState, cx: &mut Context<Noctura>) -> Div {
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
        Some(meta) => (meta_line(meta), meta.about.clone()),
        // Fără metadate (fără internet, de exemplu) spunem de ce lipsește descrierea.
        None if d.loaded => (
            String::new(),
            tr("Detaliile nu s-au putut aduce acum. Titlul se poate reda oricum.").to_string(),
        ),
        None => (String::new(), String::new()),
    };
    let rating = d.meta.as_ref().and_then(|meta| meta.rating);
    let meta = rating_line(rating, line, 15.).text_color(rgb(TEXT_MUTED));
    // Descrierea ia tot spațiul rămas, iar lista din dreapta are lățime fixă.
    // Lățimea descrierii e dată, nu lăsată flexbox-ului: cu `flex_1`, GPUI măsura
    // textul mai lat decât îl desena, fereastra ieșea prea scundă și jos se tăia
    // „Mai multe ca acesta”.
    let left = div()
        .w(px(text_width()))
        .flex_none()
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
        .w(px(FACTS))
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
    div().flex().gap(px(GAP)).child(left).child(facts)
}

/// Lista din dreapta („Regie”, „Licență”) și spațiul dintre ea și descriere.
const FACTS: f32 = 240.;
const GAP: f32 = 32.;

/// Cât rămâne descrierii din lățimea ferestrei, după margini și lista din dreapta.
fn text_width() -> f32 {
    (dialog_width() - 2. * layout::side() - FACTS - GAP).max(160.)
}
