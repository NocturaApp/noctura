//! Meniul avatarului: cine se uită acum, celelalte profiluri (un clic schimbă
//! profilul, `menu_viewers.rs`), setările, sursele, configurarea de la prima
//! pornire și ieșirea din aplicație. La profilul „Copii” setările lipsesc.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Styled, div, px, rgb,
};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::menu_language::language_row;
use crate::menu_viewers::{manage_row, viewer_rows};
use crate::nav_menu::{divider, menu_item, panel};
use crate::noctura::{Noctura, Screen};
use crate::settings::SettingsTab;
use crate::theme::TEXT_MUTED;
use crate::this_computer::on_this_computer;
use crate::viewer::Viewer;
use crate::who_avatar::avatar;

pub fn profile_panel(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let quit = div()
        .id("quit")
        .px(px(12.))
        .py(px(10.))
        .rounded(px(8.))
        .text_size(px(14.))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x252D42)))
        .on_press(cx.listener(|_, _: &ClickEvent, _, cx| cx.quit()))
        .child(tr("Ieși din Noctura"));
    let mut el = panel(260.)
        .child(header(noctura.viewers.all.now()))
        .child(divider())
        .child(viewer_rows(noctura, cx));
    if !noctura.kids() {
        el = el.child(manage_row(cx)).child(divider());
        el = el.child(settings_rows(cx)).child(divider());
    } else {
        el = el.child(divider());
    }
    el.child(language_row(cx)).child(divider()).child(quit)
}

fn settings_rows(cx: &mut Context<Noctura>) -> Div {
    div()
        .flex()
        .flex_col()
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
}

fn header(viewer: &Viewer) -> Div {
    let words = match viewer.kids {
        true => tr("Profil pentru copii").to_string(),
        false => on_this_computer(tr("Biblioteca de pe acest Mac")),
    };
    let text = div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(
            div()
                .font_weight(FontWeight::BOLD)
                .child(viewer.name.clone()),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(TEXT_MUTED))
                .child(words),
        );
    div()
        .px(px(12.))
        .py(px(8.))
        .flex()
        .items_center()
        .gap(px(12.))
        .child(avatar(viewer, 36.))
        .child(text)
}
