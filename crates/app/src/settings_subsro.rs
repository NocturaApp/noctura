//! Sub rândul „Subs.ro” din „Surse și add-on-uri”: pașii prin care omul își face
//! cheia gratuită, câmpul în care o lipește și ce se întâmplă cu ea. Totul din
//! aplicație, fără pagina de configurare a add-on-ului: Noctura face singură
//! linkul cu cheia (`subsro.rs`).

use gpui::{ClickEvent, Context, Div, ParentElement, Styled, Window, div, px, rgb};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::settings_parts::{NOTE, outline_button};
use crate::subsro::KEY_PAGE;
use crate::text_input::text_field;
use crate::theme::{BG, SAFE, TEXT_MUTED};

const STEPS: [&str; 3] = [
    "1. Fă-ți un cont gratuit pe subs.ro și intră în el.",
    "2. Deschide pagina cheii cu butonul de mai jos și generează o cheie API.",
    "3. Copiază cheia și lipește-o aici. Noctura o ține minte.",
];

pub fn key_panel(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let mut steps = div().flex().flex_col().gap(px(4.));
    for step in STEPS {
        steps = steps.child(tr(step));
    }
    let field = text_field(
        "settings-subsro-key",
        &noctura.prefs.subsro_key,
        tr("Cheia ta de pe subs.ro"),
        |s| &mut s.prefs.subsro_key,
        window,
        cx,
    );
    let open = outline_button("settings-subsro-page", "Deschide subs.ro", 44.)
        .on_press(cx.listener(|_, _: &ClickEvent, _, cx| cx.open_url(KEY_PAGE)));
    let row = div()
        .flex()
        .gap(px(10.))
        .child(field.flex_1().bg(rgb(BG)))
        .child(open);
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .text_size(px(14.))
        .text_color(rgb(TEXT_MUTED))
        .child(tr(
            "Fiecare are cheia lui, ca limita zilnică de la subs.ro să fie doar a ta.",
        ))
        .child(steps)
        .child(row)
        .child(status(noctura.prefs.subsro_key.text.trim().is_empty()))
}

/// Ce face Noctura acum: nimic fără cheie, româna care lipsește cu ea.
fn status(empty: bool) -> Div {
    let (text, color) = match empty {
        true => ("Fără cheie, Noctura nu întreabă subs.ro.", NOTE),
        false => (
            "Cheia e pusă. Româna de la subs.ro apare în player doar la filmele care n-o au deja, din film sau de la OpenSubtitles.",
            SAFE,
        ),
    };
    let privacy = "Cheia și titlul filmului trec prin add-on-ul subs.ro făcut de comunitate, care le dă mai departe la subs.ro.";
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(div().text_color(rgb(color)).child(tr(text)))
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(NOTE))
                .child(tr(privacy)),
        )
}
