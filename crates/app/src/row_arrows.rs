//! Titlul unui rând de pe Acasă și săgețile lui. Titlul deschide pagina
//! rândului (`row_page.rs`), cu toate titlurile lui. Săgețile apar doar cu
//! mouse-ul peste rând, ca pe Netflix, și doar spre partea în care mai e ceva
//! de văzut; fără ele, cu un mouse simplu, un rând lung nu se putea derula.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, div, linear_color_stop, linear_gradient, px, rgb, rgba,
};

use crate::focus_scroll::{scroll_sideways, sideways_room};
use crate::icon::icon;
use crate::layout;
use crate::noctura::Noctura;
use crate::theme::{BG, TEXT, TEXT_MUTED};

/// Grupul rândului, pentru `group_hover`.
pub const ROW_GROUP: &str = "home-row";

/// Titlul, cu „›” care apare la hover, ca omul să vadă că se poate apăsa.
pub fn row_title(
    index: usize,
    name: impl Into<gpui::SharedString>,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    div()
        .id(("row-title", index))
        .mx(px(layout::side()))
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(22.))
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .hover(|s| s.text_color(rgb(TEXT_MUTED)))
        .child(name.into())
        .child(
            div()
                .opacity(0.)
                .group_hover(ROW_GROUP, |s| s.opacity(1.))
                .child(icon("chevron-right", 18., TEXT)),
        )
        .on_click(cx.listener(move |noctura, _: &ClickEvent, window, cx| {
            noctura.open_row(index, window, cx)
        }))
}

/// Săgețile peste marginile rândului; `strip` e chiar rândul derulabil.
pub fn with_arrows(index: usize, strip: Stateful<Div>, cx: &mut Context<Noctura>) -> Div {
    let (left, right) = sideways_room(("row", index));
    let mut holder = div().relative().child(strip);
    if left {
        holder = holder.child(arrow(index, -1., cx).left_0());
    }
    if right {
        holder = holder.child(arrow(index, 1., cx).right_0());
    }
    holder
}

/// O săgeată cât marginea paginii, pe un fundal care se pierde spre carduri.
fn arrow(index: usize, step: f32, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let (id, name, angle) = match step < 0. {
        true => ("row-left", "chevron-left", 270.),
        false => ("row-right", "chevron-right", 90.),
    };
    let fade = linear_gradient(
        angle,
        linear_color_stop(rgba(BG << 8 | 0x00), 0.),
        linear_color_stop(rgba(BG << 8 | 0xD9), 0.6),
    );
    div()
        .id((id, index))
        .absolute()
        .top(px(18.))
        .bottom(px(30.))
        .w(px(layout::side()))
        .flex()
        .items_center()
        .justify_center()
        .bg(fade)
        .cursor_pointer()
        .opacity(0.)
        .group_hover(ROW_GROUP, |s| s.opacity(1.))
        .child(icon(name, 30., TEXT))
        .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
            cx.stop_propagation();
            scroll_sideways(("row", index), step);
            cx.notify();
        }))
}
