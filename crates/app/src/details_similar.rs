//! „Mai multe ca acesta”: rânduri de câte 3 cu alte titluri din rândul sau din
//! căutarea din care s-a deschis titlul (vezi `Noctura::related`). Click pe unul
//! deschide detaliile lui în aceeași fereastră. Fără astfel de titluri, secțiunea lipsește.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ObjectFit, ParentElement,
    SharedString, Stateful, Styled, StyledImage, div, px, rgb,
};

use crate::catalog::Card;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::thumbs_wide::card_image;
use crate::tmdb_titles::card_title;

pub fn similar(related: &[Card], cx: &mut Context<Noctura>) -> Div {
    if related.is_empty() {
        return div();
    }
    // Trei carduri pe rând, de lățimi egale (`flex_1`).
    let mut grid = div().flex().flex_col().gap(px(16.));
    let mut line = div().flex().gap(px(16.));
    for (index, c) in related.iter().enumerate() {
        line = line.child(similar_card(c, cx));
        if index % 3 == 2 {
            grid = grid.child(line);
            line = div().flex().gap(px(16.));
        }
    }
    grid = grid.child(line);
    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            div()
                .text_size(px(22.))
                .font_weight(FontWeight::BOLD)
                .child(tr("Mai multe ca acesta")),
        )
        .child(grid)
}

fn similar_card(c: &Card, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let item = c.item.clone();
    // Pozele sunt 16:9, iar o coloană are ~270 px, deci 152 px înălțime.
    let mut picture = div().relative().h(px(152.));
    // Copia lată (`thumbs_wide.rs`) are mărimea pozei, deci colțurile de sus se văd
    // rotunjite; cardul taie doar dreptunghiular.
    if let Some(art) = card_image(&c.item.art) {
        let art = art.absolute().size_full().rounded_t(px(8.));
        picture = picture.child(art.object_fit(ObjectFit::Cover));
    }
    // Titlul pe un singur rând și linia anului mereu prezentă (goală, dacă nu-l
    // știm), ca toate cardurile să aibă aceeași înălțime.
    let info = match c.info.is_empty() {
        true => SharedString::from("\u{a0}"),
        false => c.info.clone(),
    };
    let text = div()
        .p(px(14.))
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::BOLD)
                .truncate()
                .child(card_title(&c.item.id, &c.item.name)),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(0x8A93AA))
                .child(info),
        );
    div()
        .id(c.item.id.clone())
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .rounded(px(8.))
        .overflow_hidden()
        .bg(rgb(0x1F2638))
        .cursor_pointer()
        .hover(|st| st.bg(rgb(0x252D42)))
        .on_press(cx.listener(move |noctura, _: &ClickEvent, window, cx| {
            noctura.open_details(item.clone(), window, cx)
        }))
        .child(picture)
        .child(text)
}
