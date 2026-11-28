//! Cardul unei părți de serial, cu același aspect ca `card::card`. Acela deschide
//! fereastra unui film, de aceea părțile au cardul lor, care deschide serialul.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ObjectFit, ParentElement, Stateful,
    Styled, StyledImage, div, img, linear_color_stop, linear_gradient, px, relative, rgb, rgba,
};

use crate::card::RADIUS;
use crate::card_parts::{circle_button, progress_bar};
use crate::catalog::art_path;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::series_data::PARTS;
use crate::swell::Swell;
use crate::theme::{SURFACE, TEXT_ON_ART};

pub fn part_card(index: usize, cx: &mut Context<Swell>) -> Stateful<Div> {
    let part = &PARTS[index];
    let shade = linear_gradient(
        0.,
        linear_color_stop(rgba(0x000000D9), 0.),
        linear_color_stop(rgba(0x00000000), 0.6),
    );
    // Doar prima parte e începută: trei capitole văzute și jumătate din al patrulea.
    let (info, progress) = match index {
        0 => (tr("Cap. 4 · Rămas 8 min").to_string(), Some(3.6 / 13.)),
        _ => (
            tr("{an} · {n} capitole")
                .replace("{an}", part.year)
                .replace("{n}", &part.chapters.to_string()),
            None,
        ),
    };

    // Fiecare strat își rotunjește colțurile, ca în `card::card`.
    let el = div()
        .id(("series-card", index))
        .group("series-card")
        .relative()
        .flex_none()
        .w(px(300.))
        .h(px(169.))
        .overflow_hidden()
        .rounded(px(RADIUS))
        .bg(rgb(SURFACE))
        .cursor_pointer()
        .on_press(cx.listener(move |swell, _: &ClickEvent, window, cx| {
            swell.open_series(index, window, cx)
        }))
        .child(
            img(art_path(part.art))
                .absolute()
                .size_full()
                .rounded(px(RADIUS))
                .object_fit(ObjectFit::Cover),
        )
        .child(div().absolute().size_full().rounded(px(RADIUS)).bg(shade))
        .child(caption(part.name, info));
    match progress {
        Some(progress) => el.child(progress_bar(progress)),
        None => el,
    }
}

/// Ca la filme, durata și butonul apar doar la hover, ca grila să rămână curată.
fn caption(name: &'static str, info: String) -> Div {
    let on_hover = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(px(13.))
        .text_color(rgb(TEXT_ON_ART))
        .opacity(0.)
        .group_hover("series-card", |s| s.opacity(1.))
        .child(circle_button("play", true))
        .child(info);
    div()
        .absolute()
        .left(px(14.))
        .right(px(14.))
        .bottom(px(16.))
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .text_size(px(20.))
                .font_weight(FontWeight::BOLD)
                .line_height(relative(1.1))
                .child(name),
        )
        .child(on_hover)
}
