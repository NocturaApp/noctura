//! Câmpul cu folderul în care stau filmele, cu butonul „Alege…” care deschide
//! fereastra sistemului; folderul poate fi și pe un disc extern (PLAN.md, secțiunea 6).
//! Dacă folderul ales nu merge (disc scos, fără drept de scriere), motorul folosește
//! folderul obișnuit (`cache_dir.rs`), iar aici spunem asta, ca să nu fie o surpriză.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Styled, Window, div, px, rgb,
};

use crate::focus_press::OnPress;
use crate::settings_parts::{field_block, outline_button, warning};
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
    let choose = outline_button("settings-folder-pick", "Alege…", 48.)
        .on_press(cx.listener(|_, _: &ClickEvent, _, cx| pick_path(true, use_folder, cx)));
    let row = div()
        .id("settings-folder-row")
        .flex()
        .gap(px(10.))
        .child(field.flex_1().h(px(48.)).bg(rgb(SURFACE)))
        .child(choose);
    let block = field_block(
        "Folderul pentru filme",
        row,
        Some("Poate fi și pe un disc extern."),
    );
    // Doar pentru alegerea încercată; una nouă se verifică după ce ieși din Setări.
    let tried = swell.prefs.cache_folder.text.trim() == swell.cache_dir.choice;
    match swell.cache_dir.fell_back && tried {
        true => div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(block)
            .child(warning(FELL_BACK)),
        false => block,
    }
}

/// Un folder ales din fereastra sistemului e întreg, deci îl aplicăm pe loc: motorul
/// pornește pe el și cifrele de mai sus („Liber pe disc”) sunt ale lui, nu ale
/// celui vechi. Unul tastat se aplică abia la ieșirea din Setări (`swell_net.rs`),
/// ca motorul să nu pornească din nou la fiecare literă.
fn use_folder(swell: &mut Swell, path: String, cx: &mut Context<Swell>) {
    swell.prefs.cache_folder.text = path;
    swell.apply_folder(cx);
    swell.refresh_usage(cx);
}

const FELL_BACK: &str = "Folderul ales nu se poate folosi: lipsește sau nu se poate scrie în el. Până îl repari, filmele se descarcă în folderul obișnuit al aplicației.";
