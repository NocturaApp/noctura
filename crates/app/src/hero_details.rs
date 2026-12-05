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
use crate::noctura::Noctura;
use crate::rating_badge::rating_line;
use crate::theme::{ACCENT, TEXT_ON_ART};
use crate::title_meta::{meta_line, shown_title};

/// Descrierile de pe archive.org pot fi lungi; sub titlu încap cam trei rânduri.
const ABOUT_LETTERS: usize = 200;

/// Un titlu scurt („Sintel”) stă mare, ca un afiș; unul lung („Insidious: Out of
/// the Further”) ar ocupa trei rânduri și ar acoperi poza, deci se micșorează.
/// Titlul are cel mult două rânduri: „The Over-the-Hill Gang” (22 de litere) nu
/// încăpea la 76 și se tăia la „Ga”, de aceea pragul mare e 18.
fn title_size(name: &str) -> f32 {
    let letters = name.chars().count();
    let big = match letters {
        0..=12 => 104.,
        13..=18 => 76.,
        19..=36 => 58.,
        _ => 46.,
    };
    layout::pick(big, 44_f32.min(big))
}

pub fn details(f: &Featured, cx: &mut Context<Noctura>) -> Div {
    let for_play = f.item.clone();
    let for_more = f.item.clone();
    let play = play_button().id("play").on_press(cx.listener(
        move |noctura, _: &ClickEvent, window, cx| noctura.play_hero(for_play.clone(), window, cx),
    ));
    let more = more_button().id("more").on_press(cx.listener(
        move |noctura, _: &ClickEvent, window, cx| {
            noctura.open_details(for_more.clone(), window, cx)
        },
    ));
    // Anul, durata și descrierea vin cu metadatele; fără ele, lipsesc.
    let (line, about, rating) = match &f.meta {
        Some(meta) => (meta_line(meta), short(&meta.about, ABOUT_LETTERS), meta.rating),
        None => (String::new(), String::new(), None),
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
    let title = shown_title(f.meta.as_ref(), &f.item.name);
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
                .text_size(px(title_size(&title)))
                .line_height(relative(0.95))
                .line_clamp(2)
                .font_weight(FontWeight::BOLD)
                .child(title),
        )
        .child(rating_line(rating, line, 16.).text_color(rgb(TEXT_ON_ART)))
        .child(about)
        .child(div().flex().gap(px(12.)).mt(px(6.)).child(play).child(more));
    // „Ai rămas la …” apare doar dacă titlul e început și nevăzut până la capăt.
    if let Some(watched) = f.watched {
        text = text.child(resume_bar(watched));
    }
    text
}
