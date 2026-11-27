//! Meniurile derulante din bara de sus: ce meniu e deschis, fundalul invizibil
//! care îl închide la click în afara lui și rama comună a panourilor.

use gpui::{
    ClickEvent, Context, Deferred, Div, InteractiveElement, MouseButton, MouseDownEvent,
    ParentElement, Stateful, StatefulInteractiveElement, Styled, Window, deferred, div, px, rgb,
};

use crate::menu_downloads::downloads_panel;
use crate::menu_profile::profile_panel;
use crate::menu_protection::protection_panel;
use crate::overlay::{backdrop, window_layer};
use crate::theme::SURFACE;
use crate::top_nav::TopNav;

#[derive(Clone, Copy, PartialEq)]
pub enum NavMenu {
    Downloads,
    Protection,
    Profile,
}

impl NavMenu {
    pub fn id(self) -> &'static str {
        match self {
            NavMenu::Downloads => "menu-downloads",
            NavMenu::Protection => "menu-protection",
            NavMenu::Profile => "menu-profile",
        }
    }
}

/// Fundalul invizibil: un click oriunde în afara panoului închide meniul. Tot
/// el face ca un al doilea click pe același buton să închidă meniul.
pub fn menu_backdrop(window: &Window, cx: &mut Context<TopNav>) -> Deferred {
    let close = cx.listener(|nav, _: &MouseDownEvent, _, cx| nav.close(cx));
    window_layer(
        1,
        backdrop(window, 0x00000000).on_mouse_down(MouseButton::Left, close),
    )
}

/// Panoul, aliniat la dreapta butonului și chiar sub el.
pub fn menu_panel(menu: NavMenu, cx: &mut Context<TopNav>) -> Deferred {
    let content = match menu {
        NavMenu::Downloads => downloads_panel(cx),
        NavMenu::Protection => protection_panel(cx),
        NavMenu::Profile => profile_panel(cx),
    };
    deferred(div().absolute().top(px(52.)).right_0().child(content)).with_priority(2)
}

/// Rama comună: fundal închis, colțuri rotunjite, umbră.
pub fn panel(width: f32) -> Div {
    div()
        .w(px(width))
        .p(px(8.))
        .flex()
        .flex_col()
        .rounded(px(12.))
        .bg(rgb(SURFACE))
        .border_1()
        .border_color(rgb(0x2A3247))
        .shadow_lg()
        .occlude()
}

/// Un rând pe care se poate da click; deocamdată doar închide meniul, până
/// există ecranele spre care duce (setări, descărcări).
pub fn menu_item(label: &'static str, cx: &mut Context<TopNav>) -> Stateful<Div> {
    div()
        .id(label)
        .px(px(12.))
        .py(px(10.))
        .rounded(px(8.))
        .text_size(px(14.))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x252D42)))
        .on_click(cx.listener(|nav, _: &ClickEvent, _, cx| nav.close(cx)))
        .child(label)
}

pub fn divider() -> Div {
    div().my(px(6.)).h(px(1.)).bg(rgb(0x2A3247))
}
