//! Rândul de sub câmp: câteva căutări sugerate, ca pastile care completează
//! câmpul la click, și în dreapta câte surse au fost întrebate.

use gpui::{
    ClickEvent, Context, Div, ParentElement, StatefulInteractiveElement, Styled, div, px, rgb,
};

use crate::chip::chip;
use crate::lang::tr;
use crate::swell::Swell;
use crate::theme::ACCENT;

/// Mutat față de TEXT_MUTED, ca eticheta să nu concureze cu pastilele.
const FAINT: u32 = 0x8A93AA;

const SUGGESTIONS: [&str; 5] = [
    "Big Buck Bunny",
    "Tears of Steel",
    "Blender Studio",
    "Comedie",
    "Groază",
];

pub fn search_hints(swell: &Swell, cx: &mut Context<Swell>) -> Div {
    let query = swell.search.query.text.to_lowercase();
    let mut row = div().flex().flex_wrap().items_center().gap(px(10.)).child(
        div()
            .mr(px(6.))
            .text_size(px(15.))
            .text_color(rgb(FAINT))
            .child(tr("Ai putea căuta și:")),
    );
    for (index, label) in SUGGESTIONS.iter().enumerate() {
        // Pastila arată textul în limba aleasă și tot așa îl scrie în câmp;
        // potrivirea caută genul în ambele limbi, deci îl găsește oricum.
        let label = tr(*label);
        let fill = cx.listener(move |swell, _: &ClickEvent, window, cx| {
            swell.search.query.text = label.to_string();
            window.focus(&swell.search.query.focus);
            cx.notify();
        });
        let active = query == label.to_lowercase();
        row = row.child(chip(("search-hint", index), label, active).on_click(fill));
    }
    row.child(sources_note())
}

/// Starea surselor, ca în design; deocamdată fixă, până vin sursele adevărate.
fn sources_note() -> Div {
    div()
        .ml_auto()
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(px(13.))
        .text_color(rgb(FAINT))
        .child(div().size(px(8.)).rounded_full().bg(rgb(ACCENT)))
        .child(tr("4 surse căutate, una cu probleme"))
}
