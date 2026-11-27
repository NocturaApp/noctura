//! Imaginea mare de sus de pe Acasă: titlul recomandat, cu „Redă” și „Mai multe”.
//! Două gradiente întunecă stânga și josul imaginii, ca textul să se citească
//! pe orice poză și rândurile de dedesubt să intre lin peste ea.

use gpui::{
    ClickEvent, Context, Div, Entity, FontWeight, InteractiveElement, IntoElement, ObjectFit,
    ParentElement, StatefulInteractiveElement, Styled, StyledImage, div, img, linear_color_stop,
    linear_gradient, px, relative, rgb, rgba,
};

use crate::catalog::{Featured, art_path};
use crate::hero_buttons::{more_button, play_button, resume_bar};
use crate::home::Home;
use crate::theme::{ACCENT, BG, BG_CLEAR, TEXT_ON_ART};
use crate::top_nav::TopNav;

pub fn hero(f: &Featured, top_nav: Entity<TopNav>, cx: &mut Context<Home>) -> impl IntoElement {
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
        .h(px(760.))
        .overflow_hidden()
        .child(
            img(art_path(f.art))
                .absolute()
                .size_full()
                .object_fit(ObjectFit::Cover),
        )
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
        .child(details(f, cx))
}

fn details(f: &Featured, cx: &mut Context<Home>) -> Div {
    let name = f.name;
    let more = more_button().id("more").on_click(
        cx.listener(move |home, _: &ClickEvent, window, cx| home.open_details(name, window, cx)),
    );
    div()
        .absolute()
        .left(px(48.))
        .top(px(190.))
        .max_w(px(600.))
        .flex()
        .flex_col()
        .gap(px(18.))
        .child(
            div()
                .text_size(px(14.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(ACCENT))
                .child(f.kicker),
        )
        .child(
            div()
                .text_size(px(104.))
                .line_height(relative(0.95))
                .font_weight(FontWeight::BOLD)
                .child(f.name),
        )
        .child(
            div()
                .text_size(px(16.))
                .text_color(rgb(TEXT_ON_ART))
                .child(f.meta),
        )
        .child(
            div()
                .text_size(px(19.))
                .line_height(relative(1.5))
                .text_color(rgb(TEXT_ON_ART))
                .child(f.about),
        )
        .child(
            div()
                .flex()
                .gap(px(12.))
                .mt(px(6.))
                .child(play_button())
                .child(more),
        )
        .child(resume_bar(f))
}
