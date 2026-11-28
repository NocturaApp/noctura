//! Alegerea limbii din meniul profilului: câte o pastilă pentru fiecare limbă.
//! Stă în meniu, nu doar în Setări, ca oricine să o găsească repede, chiar
//! dacă nu înțelege limba în care e acum interfața.

use gpui::{
    ClickEvent, Context, Div, ParentElement, StatefulInteractiveElement, Styled, div, px, rgb,
};

use crate::chip::chip;
use crate::lang::{self, tr};
use crate::swell::Swell;
use crate::theme::TEXT_MUTED;

pub fn language_row(cx: &mut Context<Swell>) -> Div {
    let mut chips = div().flex().gap(px(8.));
    for (index, language) in lang::ALL.into_iter().enumerate() {
        let pick = cx.listener(move |_, _: &ClickEvent, _, cx| {
            lang::set(language);
            // Toată interfața se redesenează, deci fiecare text se traduce din nou.
            cx.notify();
        });
        let active = lang::current() == language;
        chips = chips.child(chip(("language", index), language.name(), active).on_click(pick));
    }
    div()
        .px(px(12.))
        .py(px(8.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(TEXT_MUTED))
                .child(tr("Limba")),
        )
        .child(chips)
}
