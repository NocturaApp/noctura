//! Alegerea limbii din primul pas al configurării: un buton care arată limba
//! de acum și deschide, dedesubt, aceeași listă ca în meniul profilului. Stă
//! chiar pe primul ecran, ca cine nu citește româna să treacă pe altă limbă
//! înainte de restul configurării.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, MouseButton, MouseDownEvent, ParentElement,
    Styled, Window, deferred, div, px, rgb,
};

use crate::anim::fade_up;
use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::{self, tr};
use crate::menu_language::language_list;
use crate::nav_menu::panel;
use crate::noctura::Noctura;
use crate::overlay::{backdrop, window_layer};
use crate::theme::{TEXT, TEXT_MUTED};

pub fn language_select(open: bool, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let toggle = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        noctura.setup.languages_open = !noctura.setup.languages_open;
        cx.notify();
    });
    let button = div()
        .id("setup-language")
        .relative()
        .w(px(220.))
        .h(px(44.))
        .px(px(14.))
        .flex()
        .items_center()
        .gap(px(10.))
        .rounded(px(8.))
        .bg(rgb(0x1B2234))
        .border_1()
        .border_color(rgb(0x2A3247))
        .text_size(px(14.))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x252D42)))
        .on_press(toggle)
        .child(div().flex_1().child(lang::current().name()))
        .child(icon("chevron-down", 14., TEXT));
    let button = match open {
        true => button.child(close_layer(window, cx)).child(list(cx)),
        false => button,
    };
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(TEXT_MUTED))
                .child(tr("Limba")),
        )
        .child(button)
}

/// Fundalul invizibil: un click în afara listei o închide.
fn close_layer(window: &Window, cx: &mut Context<Noctura>) -> gpui::Deferred {
    let close = cx.listener(|noctura, _: &MouseDownEvent, _, cx| {
        noctura.setup.languages_open = false;
        cx.notify();
    });
    window_layer(
        1,
        backdrop(window, 0x00000000).on_mouse_down(MouseButton::Left, close),
    )
}

/// Lista, chiar sub buton, desenată deasupra restului ecranului.
fn list(cx: &mut Context<Noctura>) -> gpui::Deferred {
    let list = language_list(
        "setup-language-list",
        |noctura| noctura.setup.languages_open = false,
        cx,
    );
    let shown = fade_up("setup-language-panel", -8., panel(220.).child(list));
    deferred(div().absolute().top(px(52.)).left_0().child(shown)).with_priority(2)
}
