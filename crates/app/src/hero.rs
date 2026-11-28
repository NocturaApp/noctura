//! Imaginea mare de sus de pe Acasă: titlul recomandat, cu „Redă” și „Mai multe”.
//! Două gradiente întunecă stânga și josul imaginii, ca textul să se citească
//! pe orice poză și rândurile de dedesubt să intre lin peste ea.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, IntoElement, ObjectFit,
    ParentElement, Styled, StyledImage, div, linear_color_stop, linear_gradient, px, relative, rgb,
    rgba,
};

use crate::anim::{fade, fade_up};
use crate::archive_text::short;
use crate::catalog::Featured;
use crate::focus_press::OnPress;
use crate::hero_buttons::{more_button, play_button, resume_bar};
use crate::lang::tr;
use crate::layout;
use crate::swell::Swell;
use crate::theme::{ACCENT, BG, BG_CLEAR, TEXT_ON_ART};
use crate::thumbs::art_image;

/// Descrierile de pe archive.org pot fi lungi; sub titlu încap cam trei rânduri.
const ABOUT_LETTERS: usize = 200;

/// `visit` vine de la `Swell`: la fiecare intrare pe Acasă imaginea și textul apar din nou animat.
pub fn hero(f: &Featured, visit: usize, top_nav: Div, cx: &mut Context<Swell>) -> impl IntoElement {
    let left_shade = linear_gradient(
        90.,
        linear_color_stop(rgba(0x0B0F1AF2), 0.),
        linear_color_stop(rgba(BG_CLEAR), 0.66),
    );
    let bottom_fade = linear_gradient(
        0.,
        linear_color_stop(rgb(BG), 0.),
        linear_color_stop(rgba(BG_CLEAR), 1.),
    );

    // `Cover` mărește poza peste marginea bannerului; `overflow_hidden` o taie.
    div()
        .relative()
        .w_full()
        .h(px(layout::pick(760., 420.)))
        .overflow_hidden()
        .child(fade(("hero-art", visit), 700, picture(f)))
        .child(div().absolute().size_full().bg(left_shade))
        .child(
            div()
                .absolute()
                .bottom_0()
                .w_full()
                .h(px(260.))
                .bg(bottom_fade),
        )
        .child(top_nav)
        .child(
            div()
                .absolute()
                // Cu marginea dreaptă textul are o lățime și se rupe pe rânduri
                // în fereastra îngustă, în loc să iasă din ecran.
                .left(px(layout::side()))
                .right(px(layout::side()))
                .top(px(layout::pick(190., 84.)))
                .max_w(px(600.))
                .child(fade_up(("hero-text", visit), 28., details(f, cx))),
        )
}

/// Imaginea titlului; cât o miniatură încă se descarcă, rămâne fundalul.
fn picture(f: &Featured) -> Div {
    let el = div().absolute().size_full();
    match art_image(&f.item.art) {
        Some(picture) => el.child(picture.size_full().object_fit(ObjectFit::Cover)),
        None => el,
    }
}

fn details(f: &Featured, cx: &mut Context<Swell>) -> Div {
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
    // Anul, durata și descrierea vin de la archive.org; până sosesc, lipsesc.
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
                .child(tr(f.kicker)),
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
