//! Lista „Alege altă versiune”: câte un rând pentru fiecare sursă găsită, cu un
//! buton radio. Separată de `details_versions.rs`, ca fișierele să rămână scurte.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px, relative, rgb,
};

use crate::catalog::Version;
use crate::details_versions::{BOX, LINE};
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::swell::Swell;
use crate::theme::{ACCENT, TEXT_MUTED};

pub fn version_list(all: &[Version], picked: usize, cx: &mut Context<Swell>) -> Div {
    let mut list = div().flex().flex_col().border_t_1().border_color(rgb(LINE));
    for (index, v) in all.iter().enumerate() {
        list = list.child(version_row(index, v, index == picked, cx));
    }
    list.child(
        div()
            .px(px(18.))
            .py(px(14.))
            .text_size(px(13.))
            .line_height(relative(1.5))
            .text_color(rgb(0x8A93AA))
            .child(tr("Pornim primele 3 surse în paralel câteva secunde și o păstrăm pe cea mai rapidă. Dacă viteza scade sub cât cere filmul, trecem singuri pe alta, din același loc.")),
    )
}

fn version_row(index: usize, v: &Version, on: bool, cx: &mut Context<Swell>) -> Stateful<Div> {
    let (ring, dot) = match on {
        true => (ACCENT, ACCENT),
        false => (0x5E6782, BOX),
    };
    let radio = div()
        .size(px(18.))
        .flex_none()
        .rounded_full()
        .border_2()
        .border_color(rgb(ring))
        .flex()
        .items_center()
        .justify_center()
        .child(div().size(px(8.)).rounded_full().bg(rgb(dot)));
    let mut row = div()
        .id(("version", index))
        .px(px(18.))
        .py(px(14.))
        .flex()
        .items_center()
        .gap(px(14.))
        .border_b_1()
        .border_color(rgb(LINE))
        .text_size(px(14.))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x252D42)))
        .on_press(cx.listener(move |swell, _: &ClickEvent, _, cx| swell.pick_version(index, cx)))
        .child(radio)
        .child(
            div()
                .w(px(56.))
                .flex_none()
                .font_weight(FontWeight::BOLD)
                .child(v.quality),
        )
        .child(div().w(px(170.)).flex_none().child(tr(v.source)))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .text_color(rgb(TEXT_MUTED))
                .child(tr(v.detail)),
        )
        .child(
            div()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(v.tag_color))
                .child(tr(v.tag)),
        );
    if on {
        row = row.bg(rgb(0x252D42));
    }
    row
}
