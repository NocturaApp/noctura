//! Partea de sus a ferestrei serialului: imaginea părții alese, butonul X,
//! titlul, „Continuă” și butonul care păstrează toată partea pe disc.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ObjectFit, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, StyledImage, div, img, linear_color_stop, linear_gradient,
    px, relative, rgb, rgba,
};

use crate::anim::fade;
use crate::catalog::art_path;
use crate::icon::icon;
use crate::lang::tr;
use crate::series::SeriesState;
use crate::series_buttons::{continue_button, keep_button};
use crate::series_data::PARTS;
use crate::swell::Swell;
use crate::theme::{ACCENT, SURFACE, TEXT};

pub fn header(state: &SeriesState, cx: &mut Context<Swell>) -> Div {
    // Josul imaginii se topește în fundalul ferestrei, ca textul să se citească.
    let shade = linear_gradient(
        0.,
        linear_color_stop(rgb(SURFACE), 0.),
        linear_color_stop(rgba(0x151B2B00), 0.6),
    );
    // Imaginea se schimbă odată cu partea; id-ul cu partea în el o face să apară estompat.
    let art = img(art_path(PARTS[state.part].art))
        .absolute()
        .size_full()
        .object_fit(ObjectFit::Cover);
    let art = fade(
        ("series-hero", state.part),
        300,
        div().absolute().size_full().child(art),
    );

    div()
        .relative()
        .h(px(460.))
        .overflow_hidden()
        .child(art)
        .child(div().absolute().size_full().bg(shade))
        .child(close_button(cx))
        .child(info(state, cx))
}

fn info(state: &SeriesState, cx: &mut Context<Swell>) -> Div {
    let buttons = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(12.))
        .child(continue_button())
        .child(keep_button(state.part, state.kept[state.part], cx));
    div()
        .absolute()
        .left(px(48.))
        .right(px(48.))
        .bottom(px(32.))
        .flex()
        .flex_col()
        .gap(px(18.))
        .child(
            div()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(ACCENT))
                .child(tr("SERIAL · 3 PĂRȚI")),
        )
        .child(
            div()
                .text_size(px(68.))
                .line_height(relative(0.95))
                .font_weight(FontWeight::BOLD)
                .child("Flash Gordon"),
        )
        .child(buttons)
}

fn close_button(cx: &mut Context<Swell>) -> Stateful<Div> {
    div()
        .id("close-series")
        .absolute()
        .top(px(16.))
        .right(px(16.))
        .size(px(44.))
        .rounded_full()
        .bg(rgb(SURFACE))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x252D42)))
        .on_click(cx.listener(|swell, _: &ClickEvent, _, cx| swell.close_series(cx)))
        .child(icon("x", 20., TEXT))
}
