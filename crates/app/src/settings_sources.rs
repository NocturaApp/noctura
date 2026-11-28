//! Fila „Surse și add-on-uri” (PLAN.md, secțiunile 4 și 4b): câmpul pentru o
//! sursă nouă, lista surselor tale și nota despre ce află sursele despre tine.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, KeyDownEvent, ParentElement, Styled,
    Window, div, px, rgb,
};

use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::settings_addon_check::addon_check;
use crate::settings_parts::{CALM_BG, CALM_TEXT, heading, outline_button};
use crate::settings_picker::pick_path;
use crate::settings_source_add::{add_from_link, add_source};
use crate::settings_source_list::source_list;
use crate::swell::Swell;
use crate::text_input::text_field;
use crate::theme::{BG, SAFE, SURFACE, TEXT, TEXT_MUTED};

pub fn sources_tab(swell: &Swell, window: &Window, cx: &mut Context<Swell>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(28.))
        .child(add_box(swell, window, cx))
        .child(source_list(swell, cx))
        .child(privacy_note())
}

fn add_box(swell: &Swell, window: &Window, cx: &mut Context<Swell>) -> Div {
    let field = text_field(
        "settings-link",
        &swell.settings.link,
        "https://…/manifest.json",
        |s| &mut s.settings.link,
        window,
        cx,
    );
    // Enter în câmp face același lucru ca butonul „Adaugă”.
    let on_enter = cx.listener(|swell, event: &KeyDownEvent, _, cx| {
        if event.keystroke.key == "enter" {
            add_from_link(swell, cx);
            cx.notify();
        }
    });
    let add = div()
        .id("settings-add-source")
        .flex_none()
        .h(px(48.))
        .px(px(20.))
        .flex()
        .items_center()
        .rounded(px(8.))
        .bg(rgb(TEXT))
        .text_color(rgb(BG))
        .text_size(px(15.))
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0xE6E6E6)))
        .on_press(cx.listener(|swell, _: &ClickEvent, _, cx| {
            add_from_link(swell, cx);
            cx.notify();
        }))
        .child(tr("Adaugă"));
    let file = outline_button("settings-pick-json", "Alege fișier JSON", 48.).on_press(
        cx.listener(|_, _: &ClickEvent, _, cx| {
            pick_path(false, |swell, link, _| add_source(swell, link), cx)
        }),
    );
    let row = div()
        .flex()
        .gap(px(10.))
        .on_key_down(on_enter)
        .child(field.flex_1().h(px(48.)).bg(rgb(BG)))
        .child(add)
        .child(file);
    let boxed = div()
        .p(px(24.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .rounded(px(14.))
        .bg(rgb(SURFACE))
        .child(heading("Adaugă o sursă"))
        .child(div().text_size(px(14.)).text_color(rgb(TEXT_MUTED)).child(
            tr("Lipește linkul unui add-on Stremio (manifest.json) sau alege un fișier JSON cu definiția unei surse."),
        ))
        .child(row);
    match addon_check(swell, cx) {
        Some(check) => boxed.child(check),
        None => boxed,
    }
}

fn privacy_note() -> Div {
    div()
        .px(px(20.))
        .py(px(18.))
        .flex()
        .gap(px(12.))
        .rounded(px(12.))
        .bg(rgb(CALM_BG))
        .text_size(px(14.))
        .text_color(rgb(CALM_TEXT))
        .child(div().pt(px(2.)).child(icon("shield", 20., SAFE)))
        .child(div().flex_1().min_w(px(0.)).child(
            tr("Sursele află ce titlu cauți sau vezi, dar nu și adresa ta: cererile trec prin VPN. Nu rulăm cod din ele, doar citim răspunsurile JSON."),
        ))
}
