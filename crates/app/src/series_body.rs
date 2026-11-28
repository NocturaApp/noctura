//! Partea de jos a ferestrei serialului: descrierea, nota despre torrentul
//! comun al capitolelor, alegerea părții și lista de capitole a părții alese.

use gpui::{
    ClickEvent, Context, Div, FontWeight, ParentElement, StatefulInteractiveElement, Styled, div,
    px, relative, rgb,
};

use crate::chip::chip;
use crate::icon::icon;
use crate::lang::tr;
use crate::layout;
use crate::series_chapters::chapter_list;
use crate::series_data::{PARTS, TEXT_FAINT};
use crate::swell::Swell;
use crate::theme::{SAFE, TEXT_ON_ART};

pub fn body(part: usize, cx: &mut Context<Swell>) -> Div {
    let mut el = div()
        .pt(px(8.))
        .px(px(layout::side()))
        .pb(px(40.))
        .flex()
        .flex_col()
        .gap(px(24.))
        .child(
            div()
                .text_size(px(16.))
                .line_height(relative(1.6))
                .text_color(rgb(TEXT_ON_ART))
                .child(tr(
                    "Flash Gordon, Dale Arden și dr. Zarkov zboară spre planeta Mongo ca să \
                     oprească tiranul Ming. Serial de cinema în capitole, cu câte un final cu \
                     suspans la fiecare.",
                )),
        )
        .child(pack_note(PARTS[part].chapters))
        .child(chapters_heading(part, cx));
    // Fără titluri reale, capitolele se numesc doar „Capitolul N”; spunem de ce.
    if PARTS[part].titles.is_empty() {
        el = el.child(
            div()
                .mt(px(-12.))
                .text_size(px(13.))
                .text_color(rgb(TEXT_FAINT))
                .child(tr(
                    "Nu am găsit titlurile capitolelor în TMDB sau Cinemeta, așa că le numerotăm.",
                )),
        );
    }
    el.child(chapter_list(part))
}

fn pack_note(chapters: usize) -> Div {
    let text = tr(
        "Toate cele {} capitole sunt într-un singur torrent. Descărcăm doar capitolul \
         pe care îl vezi și începutul celui următor, ca să treci direct mai departe.",
    )
    .replace("{}", &chapters.to_string());
    div()
        .flex()
        .gap(px(12.))
        .px(px(16.))
        .py(px(14.))
        .rounded(px(10.))
        .bg(rgb(0x0E2228))
        .text_size(px(14.))
        .line_height(relative(1.5))
        .text_color(rgb(0xB5EDE7))
        .child(div().mt(px(1.)).child(icon("check", 20., SAFE)))
        .child(div().flex_1().min_w(px(0.)).child(text))
}

/// În prototip partea se alege dintr-o listă derulantă; aici sunt pastile, ca
/// toate trei să se vadă deodată și schimbarea să fie la un singur click.
fn chapters_heading(current: usize, cx: &mut Context<Swell>) -> Div {
    let mut parts = div().flex().flex_wrap().gap(px(10.));
    for (index, part) in PARTS.iter().enumerate() {
        let pick = cx.listener(move |swell, _: &ClickEvent, _, cx| {
            swell.series.part = index;
            cx.notify();
        });
        parts =
            parts.child(chip(("series-part", index), part.label, index == current).on_click(pick));
    }
    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(
            div()
                .text_size(px(22.))
                .font_weight(FontWeight::BOLD)
                .child(tr("Capitole")),
        )
        .child(parts)
}
