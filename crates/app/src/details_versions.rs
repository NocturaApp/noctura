//! Caseta „Se redă de la …”: sursa titlului și fișierul care se va reda, cu
//! mărimea lui, din metadatele archive.org. Deocamdată fiecare titlu are o singură
//! sursă, deci nu e nimic de ales; lista de versiuni (PLAN.md, secțiunea 4c) vine
//! odată cu a doua sursă.

use gpui::{Div, ParentElement, Styled, div, px, rgb};

use crate::archive::SOURCE_NAME;
use crate::archive_video::size_text;
use crate::details::DetailsState;
use crate::icon::icon;
use crate::lang::tr;
use crate::theme::SAFE;

const BOX: u32 = 0x1F2638;

pub fn versions(state: &DetailsState) -> Div {
    let d = &state.details;
    let video = match &d.meta {
        Some(meta) => meta.video.as_ref(),
        None => None,
    };
    let detail = match (video, d.loaded) {
        (Some(file), _) => format!("{} · {}", file.name, size_text(file.size)),
        (None, false) => tr("Se citesc detaliile…").to_string(),
        (None, true) => tr("Se alege cel mai mare fișier video din torrent.").to_string(),
    };
    let summary = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(tr("Se redă de la {}").replace("{}", SOURCE_NAME))
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(0x8A93AA))
                .child(detail),
        );
    div()
        .px(px(18.))
        .py(px(16.))
        .flex()
        .items_center()
        .gap(px(12.))
        .rounded(px(10.))
        .bg(rgb(BOX))
        .child(icon("check", 20., SAFE))
        .child(summary)
}
