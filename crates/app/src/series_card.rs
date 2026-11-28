//! Cardul unui serial, cu același aspect ca `card::card`. Acela deschide
//! fereastra unui film, de aceea serialele au cardul lor, care deschide serialul.
//! Un serial început spune episodul la care ai rămas („Cap. 4 · Rămas 8 min”).

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ObjectFit, ParentElement, Stateful,
    Styled, StyledImage, div, linear_color_stop, linear_gradient, px, relative, rgb, rgba,
};

use crate::card::RADIUS;
use crate::card_parts::{circle_button, progress_bar};
use crate::catalog::Card;
use crate::focus_press::OnPress;
use crate::swell::Swell;
use crate::theme::{SURFACE, TEXT_ON_ART};
use crate::thumbs::art_image;

pub fn show_card(index: usize, card: &Card, cx: &mut Context<Swell>) -> Stateful<Div> {
    let shade = linear_gradient(
        0.,
        linear_color_stop(rgba(0x000000D9), 0.),
        linear_color_stop(rgba(0x00000000), 0.6),
    );
    let info = match (card.watched, &card.item.episode) {
        (Some(watched), Some(episode)) => format!("{} · {}", episode.tag(), watched.left_on_card()),
        _ => card.info.to_string(),
    };
    let item = card.item.clone();

    // Fiecare strat își rotunjește colțurile, ca în `card::card`.
    let mut el = div()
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
            swell.open_show(item.clone(), None, window, cx)
        }));
    if let Some(picture) = art_image(&card.item.art) {
        el = el.child(
            picture
                .absolute()
                .size_full()
                .rounded(px(RADIUS))
                .object_fit(ObjectFit::Cover),
        );
    }
    el = el
        .child(div().absolute().size_full().rounded(px(RADIUS)).bg(shade))
        .child(caption(card.item.name.to_string(), info));
    match card.watched {
        Some(watched) => el.child(progress_bar(watched.progress)),
        None => el,
    }
}

/// Ca la filme, detaliile și butonul apar doar la hover, ca grila să rămână curată.
fn caption(name: String, info: String) -> Div {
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
