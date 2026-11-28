//! Meniul profilului: setări, surse, configurarea de la prima pornire și ieșirea
//! din aplicație.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Styled, div, px, rgb,
};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::menu_language::language_row;
use crate::nav_menu::{divider, menu_item, panel};
use crate::settings::SettingsTab;
use crate::swell::{Screen, Swell};
use crate::theme::TEXT_MUTED;

pub fn profile_panel(cx: &mut Context<Swell>) -> Div {
    let quit = div()
        .id("quit")
        .px(px(12.))
        .py(px(10.))
        .rounded(px(8.))
        .text_size(px(14.))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x252D42)))
        .on_press(cx.listener(|_, _: &ClickEvent, _, cx| cx.quit()))
        .child(tr("Ieși din Swell"));

    panel(240.)
        .child(header())
        .child(divider())
        .child(menu_item(
            "Setări",
            |s, w, cx| s.open_settings(SettingsTab::Privacy, w, cx),
            cx,
        ))
        .child(menu_item(
            "Surse și add-on-uri",
            |s, w, cx| s.open_settings(SettingsTab::Sources, w, cx),
            cx,
        ))
        .child(menu_item(
            "Refă configurarea",
            |s, w, cx| s.go(Screen::Setup, w, cx),
            cx,
        ))
        .child(divider())
        .child(language_row(cx))
        .child(divider())
        .child(quit)
}

fn header() -> Div {
    div()
        .px(px(12.))
        .py(px(8.))
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(
            div()
                .font_weight(FontWeight::BOLD)
                .child(tr("Profilul tău")),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(TEXT_MUTED))
                .child(tr("Biblioteca de pe acest Mac")),
        )
}
