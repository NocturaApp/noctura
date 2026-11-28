//! Textul din imaginea mare de pe Acasă: eticheta, titlul, anul și durata,
//! descrierea scurtă, butoanele „Redă” și „Mai multe” și bara „Ai rămas la …”.
//! Separat de `hero.rs`, care așază poza și gradientele.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Styled, div, px,
    relative, rgb,
};

use crate::archive_text::short;
use crate::catalog::Featured;
use crate::focus_press::OnPress;
use crate::hero_buttons::{more_button, play_button, resume_bar};
use crate::layout;
use crate::swell::Swell;
use crate::theme::{ACCENT, TEXT_ON_ART};

/// Descrierile de pe archive.org pot fi lungi; sub titlu încap cam trei rânduri.
const ABOUT_LETTERS: usize = 200;

pub fn details(f: &Featured, cx: &mut Context<Swell>) -> Div {
    let for_play = f.item.clone();
    let for_more = f.item.clone();
    let play =
        play_button()
            .id("play")
            .on_press(cx.listener(move |swell, _: &ClickEvent, window, cx| {
                swell.play(for_play.clone(), window, cx)
            }));
    let more =
        more_button()
            .id("more")
            .on_press(cx.listener(move |swell, _: &ClickEvent, window, cx| {
                swell.open_details(for_more.clone(), window, cx)
            }));
    // Anul, durata și descrierea vin cu metadatele; fără ele, lipsesc.
    let (line, about) = match &f.meta {
        Some(meta) => (meta.line(), short(&meta.about, ABOUT_LETTERS)),
        None => (String::new(), String::new()),
    };
    // Pe telefon descrierea nu mai încape sub titlu; rămâne în fereastra de detalii.
    let about = match layout::short() {
        true => div(),
        false => div()
            .text_size(px(19.))
            .line_height(relative(1.5))
            .text_color(rgb(TEXT_ON_ART))
            .child(about),
    };
    let mut text = div()
        .flex()
        .flex_col()
        .gap(px(layout::pick(18., 10.)))
        .child(
            div()
                .text_size(px(14.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(ACCENT))
                .child(f.kicker.clone()),
        )
        .child(
            div()
                .text_size(px(layout::pick(104., 44.)))
                .line_height(relative(0.95))
                .font_weight(FontWeight::BOLD)
                .child(f.item.name.clone()),
        )
        .child(
            div()
                .text_size(px(16.))
                .text_color(rgb(TEXT_ON_ART))
                .child(line),
        )
        .child(about)
        .child(div().flex().gap(px(12.)).mt(px(6.)).child(play).child(more));
    // „Ai rămas la …” apare doar dacă titlul e început și nevăzut până la capăt.
    if let Some(watched) = f.watched {
        text = text.child(resume_bar(watched));
    }
    text
}
