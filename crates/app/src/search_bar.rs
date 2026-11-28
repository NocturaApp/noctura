//! Câmpul mare de căutare: lupa, textul scris și butonul care îl șterge.
//! Folosește câmpul comun din `text_input`, doar mai mare și fără chenarul lui,
//! fiindcă chenarul îl desenează aici toată bara, cu lupă cu tot.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Stateful, Styled, Window, div, px,
    rgb, rgba,
};

use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::noctura_search::SEARCH_FIELD;
use crate::text_input::text_field;
use crate::theme::{ACCENT, TEXT_MUTED};

pub fn search_bar(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let query = &noctura.search.query;
    let border = match query.focus.is_focused(window) {
        true => ACCENT,
        false => 0x384159,
    };
    let field = text_field(
        SEARCH_FIELD,
        query,
        tr("Caută filme, genuri sau studiouri"),
        |s| &mut s.search.query,
        window,
        cx,
    )
    .flex_1()
    .min_w(px(0.))
    .h_full()
    .px(px(0.))
    .bg(rgba(0x00000000))
    .border_0()
    .text_size(px(22.));

    let mut bar = div()
        .h(px(64.))
        .px(px(20.))
        .flex()
        .items_center()
        .gap(px(14.))
        .rounded(px(10.))
        .bg(rgb(0x1B2234))
        .border_1()
        .border_color(rgb(border))
        .child(icon("search", 24., TEXT_MUTED))
        .child(field);
    // Butonul de ștergere are rost doar când e ceva de șters.
    if !query.text.is_empty() {
        bar = bar.child(clear_button(cx));
    }
    bar
}

fn clear_button(cx: &mut Context<Noctura>) -> Stateful<Div> {
    let clear = cx.listener(|noctura, _: &ClickEvent, window, cx| {
        noctura.search.query.text.clear();
        noctura.search_changed(cx);
        // Cursorul rămâne în câmp, ca să poți scrie imediat altceva.
        window.focus(&noctura.search.query.focus);
        cx.notify();
    });
    div()
        .id("search-clear")
        .size(px(44.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x252D42)))
        .on_press(clear)
        .child(icon("x", 20., TEXT_MUTED))
}
