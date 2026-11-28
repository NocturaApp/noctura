//! Câmpul cu folderul în care stau filmele, cu butonul „Alege…” care deschide
//! fereastra sistemului; folderul poate fi și pe un disc extern (PLAN.md, secțiunea 6).

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Styled, Window, div, px, rgb,
};

use crate::focus_press::OnPress;
use crate::settings_parts::{field_block, outline_button};
use crate::settings_picker::pick_path;
use crate::swell::Swell;
use crate::text_input::text_field;
use crate::theme::SURFACE;

pub fn folder(swell: &Swell, window: &Window, cx: &mut Context<Swell>) -> Div {
    let field = text_field(
        "settings-folder",
        &swell.prefs.cache_folder,
        "~/Movies/Swell",
        |s| &mut s.prefs.cache_folder,
        window,
        cx,
    );
    let choose = outline_button("settings-folder-pick", "Alege…", 48.).on_press(cx.listener(
        |_, _: &ClickEvent, _, cx| pick_path(true, |s, path| s.prefs.cache_folder.text = path, cx),
    ));
    let row = div()
        .id("settings-folder-row")
        .flex()
        .gap(px(10.))
        .child(field.flex_1().h(px(48.)).bg(rgb(SURFACE)))
        .child(choose);
    field_block(
        "Folderul pentru filme",
        row,
        Some("Poate fi și pe un disc extern."),
    )
}
