//! Câmpul cu folderul în care stau filmele, cu butonul „Alege…” care deschide
//! fereastra sistemului; folderul poate fi și pe un disc extern (PLAN.md, secțiunea 6).
//! Dacă folderul ales nu merge (disc scos, fără drept de scriere), motorul folosește
//! folderul obișnuit (`cache_dir.rs`). Câmpul păstrează alegerea, ca discul să fie
//! folosit iar când revine, deci deasupra lui scriem unde se descarcă filmele acum.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Styled, Window, div, px, rgb,
};

use crate::cache_dir::default_text;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::settings_parts::{field_block, outline_button, warning_line};
use crate::settings_picker::pick_path;
use crate::text_input::text_field;
use crate::theme::SURFACE;

pub fn folder(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let field = text_field(
        "settings-folder",
        &noctura.prefs.cache_folder,
        "~/Movies/Noctura",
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
    let tried = noctura.prefs.cache_folder.text.trim() == noctura.cache_dir.choice;
    match noctura.cache_dir.fell_back && tried {
        true => div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(warning_line(fell_back_text()))
            .child(block),
        false => block,
    }
}

/// Un folder ales din fereastra sistemului e întreg, deci îl aplicăm pe loc: motorul
/// pornește pe el și cifrele de mai sus („Liber pe disc”) sunt ale lui, nu ale
/// celui vechi. Unul tastat se aplică abia la ieșirea din Setări (`noctura_net.rs`),
/// ca motorul să nu pornească din nou la fiecare literă.
fn use_folder(noctura: &mut Noctura, path: String, cx: &mut Context<Noctura>) {
    noctura.prefs.cache_folder.text = path;
    noctura.apply_folder(cx);
    noctura.refresh_usage(cx);
}

/// Cu folderul folosit acum: câmpul îl arată tot pe cel ales, care nu merge.
fn fell_back_text() -> String {
    tr(FELL_BACK).replace("{folder}", &default_text())
}

const FELL_BACK: &str = "Folderul ales nu se poate folosi acum: discul nu e conectat sau nu se poate scrie în el. Filmele se descarcă în {folder}. Când folderul ales merge din nou, Noctura revine singură la el.";
