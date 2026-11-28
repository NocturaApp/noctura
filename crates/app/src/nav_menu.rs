//! Meniurile derulante din bara de sus: ce meniu e deschis, fundalul invizibil
//! care îl închide la click în afara lui și rama comună a panourilor.

use gpui::{
    ClickEvent, Context, Deferred, Div, InteractiveElement, MouseButton, MouseDownEvent,
    ParentElement, Stateful, StatefulInteractiveElement, Styled, Window, deferred, div, px, rgb,
};

use crate::anim::fade_up;
use crate::focus_press::OnPress;
use crate::focus_scroll::scroll_area;
use crate::lang::tr;
use crate::layout;
use crate::menu_downloads::downloads_panel;
use crate::menu_language::language_panel;
use crate::menu_pages::pages_panel;
use crate::menu_profile::profile_panel;
use crate::menu_protection::protection_panel;
use crate::noctura::Noctura;
use crate::overlay::{backdrop, window_layer};
use crate::theme::SURFACE;

#[derive(Clone, Copy, PartialEq)]
pub enum NavMenu {
    Downloads,
    Protection,
    Profile,
    /// Lista limbilor; se deschide din meniul profilului, sub același buton.
    Language,
    /// Ecranele aplicației, când filele nu mai încap în bara de sus.
    Pages,
}

impl NavMenu {
    pub fn id(self) -> &'static str {
        match self {
            NavMenu::Downloads => "menu-downloads",
            NavMenu::Protection => "menu-protection",
            NavMenu::Profile => "menu-profile",
            NavMenu::Language => "menu-language",
            NavMenu::Pages => "menu-pages",
        }
    }

    /// Butonul din bara de sus sub care stă panoul.
    pub fn button(self) -> NavMenu {
        match self {
            NavMenu::Language => NavMenu::Profile,
            other => other,
        }
    }
}

/// Fundalul invizibil: un click oriunde în afara panoului închide meniul. Tot
/// el face ca un al doilea click pe același buton să închidă meniul.
pub fn menu_backdrop(window: &Window, cx: &mut Context<Noctura>) -> Deferred {
    let close = cx.listener(|noctura, _: &MouseDownEvent, _, cx| noctura.close_menu(cx));
    window_layer(
        1,
        backdrop(window, 0x00000000).on_mouse_down(MouseButton::Left, close),
    )
}

/// Panoul, aliniat la dreapta butonului și chiar sub el.
pub fn menu_panel(menu: NavMenu, noctura: &Noctura, cx: &mut Context<Noctura>) -> Deferred {
    let content = match menu {
        NavMenu::Downloads => downloads_panel(noctura, cx),
        NavMenu::Protection => protection_panel(noctura, cx),
        NavMenu::Profile => profile_panel(noctura, cx),
        NavMenu::Language => language_panel(cx),
        NavMenu::Pages => pages_panel(cx),
    };
    // Pe un telefon ținut pe orizontală panoul poate fi mai înalt decât ecranul:
    // atunci se derulează, în loc să iasă jos din fereastră.
    let content = scroll_area("menu-scroll")
        .max_h(px(layout::height() - 72.))
        .overflow_y_scroll()
        .rounded(px(12.))
        .child(content);
    // Panoul coboară puțin din spatele butonului și se estompează, ca pe macOS.
    let shown = fade_up(menu.id(), -10., div().child(content));
    deferred(div().absolute().top(px(52.)).right_0().child(shown)).with_priority(2)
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

/// Ce face un rând din meniu: de obicei deschide un ecran. E o funcție simplă,
/// ca rândurile să se poată scrie pe un singur rând, cu `|s, w, cx| ...`.
pub type MenuAction = fn(&mut Noctura, &mut Window, &mut Context<Noctura>);

/// Un rând pe care se poate da click; închide meniul și face `action`.
pub fn menu_item(
    label: &'static str,
    action: MenuAction,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    div()
        .id(label)
        .px(px(12.))
        .py(px(10.))
        .rounded(px(8.))
        .text_size(px(14.))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x252D42)))
        .on_press(cx.listener(move |noctura, _: &ClickEvent, window, cx| {
            noctura.close_menu(cx);
            action(noctura, window, cx);
        }))
        .child(tr(label))
}

pub fn divider() -> Div {
    div().my(px(6.)).h(px(1.)).bg(rgb(0x2A3247))
}
