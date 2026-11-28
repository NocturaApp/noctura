//! „Mai multe ca acesta”: rânduri de câte 3 cu titluri asemănătoare. Click
//! pe unul deschide detaliile lui în aceeași fereastră.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ObjectFit, ParentElement, Stateful,
    Styled, StyledImage, div, img, px, relative, rgb,
};

use crate::catalog::{Similar, art_path};
use crate::demo_related;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::swell::Swell;
use crate::theme::TEXT_ON_ART;

pub fn similar(name: &str, cx: &mut Context<Swell>) -> Div {
    // Trei carduri pe rând, de lățimi egale (`flex_1`).
    let mut grid = div().flex().flex_col().gap(px(16.));
    let mut line = div().flex().gap(px(16.));
    for (index, s) in demo_related::similar(name).iter().enumerate() {
        line = line.child(similar_card(s, cx));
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

fn similar_card(s: &Similar, cx: &mut Context<Swell>) -> Stateful<Div> {
    let name = s.name;
    // Pozele sunt deja 16:9, iar o coloană are ~270 px, deci 152 px înălțime.
    let picture = div()
        .relative()
        .h(px(152.))
        .child(
            img(art_path(s.art))
                .absolute()
                .size_full()
                .object_fit(ObjectFit::Cover),
        )
        .child(
            div()
                .absolute()
                .left(px(12.))
                .bottom(px(10.))
                .text_size(px(18.))
                .font_weight(FontWeight::BOLD)
                .child(s.name),
        );
    let text = div()
        .p(px(14.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(0x8A93AA))
                .child(tr(s.meta)),
        )
        .child(
            div()
                .text_size(px(14.))
                .line_height(relative(1.5))
                .text_color(rgb(TEXT_ON_ART))
                .child(tr(s.about)),
        );
    div()
        .id(name)
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .rounded(px(8.))
        .overflow_hidden()
        .bg(rgb(0x1F2638))
        .cursor_pointer()
        .hover(|st| st.bg(rgb(0x252D42)))
        .on_press(cx.listener(move |swell, _: &ClickEvent, window, cx| {
            swell.open_details(name, window, cx)
        }))
        .child(picture)
        .child(text)
}
