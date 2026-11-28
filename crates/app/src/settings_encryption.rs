//! Ultimul rând din „Avansat”: criptarea protocolului BitTorrent (MSE/PE).
//! În design e o listă derulantă; cu doar trei variante, trei pastile se aleg
//! dintr-un singur click și se văd toate deodată.

use gpui::{ClickEvent, Context, Div, FontWeight, ParentElement, Styled, div, px, rgb};

use crate::chip::chip;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::prefs::Encryption;
use crate::settings_parts::LINE;

const CHOICES: [(Encryption, &str); 3] = [
    (Encryption::Preferred, "Preferată"),
    (Encryption::Required, "Obligatorie"),
    (Encryption::Off, "Oprită"),
];

pub fn encryption_row(current: Encryption, cx: &mut Context<Noctura>) -> Div {
    let mut choices = div().flex().gap(px(8.));
    for (index, (choice, label)) in CHOICES.iter().enumerate() {
        let choice = *choice;
        let pick = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
            noctura.prefs.encryption = choice;
            cx.notify();
        });
        let pill = chip(
            ("settings-encryption", index),
            tr(*label),
            choice == current,
        )
        .on_press(pick);
        choices = choices.child(pill);
    }
    div()
        .py(px(14.))
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(12.))
        .border_t_1()
        .border_color(rgb(LINE))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(tr("Criptarea protocolului")),
        )
        .child(choices)
}
