//! Rândul de sub câmp: câteva căutări sugerate, ca pastile care completează
//! câmpul la click, și în dreapta câte surse a întrebat ultima căutare. Sugestiile
//! sunt nume proprii (titluri, regizori), din `indexers/home/rows.json`, deci nu
//! se traduc; dacă fișierul nu are sugestii, rămâne doar starea surselor.

use gpui::{ClickEvent, Context, Div, ParentElement, Styled, div, px, rgb};

use crate::chip::chip;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::search::SearchStatus;
use crate::swell::Swell;
use crate::theme::{ACCENT, SAFE};

/// Mutat față de TEXT_MUTED, ca eticheta să nu concureze cu pastilele.
const FAINT: u32 = 0x8A93AA;

pub fn search_hints(swell: &Swell, cx: &mut Context<Swell>) -> Div {
    let search = &swell.search;
    let query = search.query.text.trim().to_lowercase();
    let mut row = div().flex().flex_wrap().items_center().gap(px(10.));
    if !search.hints.is_empty() {
        row = row.child(
            div()
                .mr(px(6.))
                .text_size(px(15.))
                .text_color(rgb(FAINT))
                .child(tr("Ai putea căuta și:")),
        );
    }
    for (index, label) in search.hints.iter().enumerate() {
        let text = label.clone();
        let fill = cx.listener(move |swell, _: &ClickEvent, window, cx| {
            swell.search.query.text = text.to_string();
            swell.search_changed(cx);
            window.focus(&swell.search.query.focus);
        });
        let active = query == label.to_lowercase();
        row = row.child(chip(("search-hint", index), label.clone(), active).on_press(fill));
    }
    match search.status {
        SearchStatus::Done | SearchStatus::Failed => row.child(sources_note(swell)),
        SearchStatus::Idle | SearchStatus::Loading => row,
    }
}

/// „O sursă căutată” sau „3 surse căutate, 1 cu probleme”, din ultima căutare.
fn sources_note(swell: &Swell) -> Div {
    let search = &swell.search;
    let mut text = match search.searched {
        1 => tr("O sursă căutată").to_string(),
        many => tr("{} surse căutate").replace("{}", &many.to_string()),
    };
    if search.failed > 0 {
        text.push_str(", ");
        text.push_str(&tr("{} cu probleme").replace("{}", &search.failed.to_string()));
    }
    let dot = match search.failed {
        0 => SAFE,
        _ => ACCENT,
    };
    div()
        .ml_auto()
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(px(13.))
        .text_color(rgb(FAINT))
        .child(div().size(px(8.)).rounded_full().bg(rgb(dot)))
        .child(text)
}
