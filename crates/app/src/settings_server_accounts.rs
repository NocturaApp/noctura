//! Conturile serverului de acasă, pe fila „Server acasă”: lista, cu „Șterge” la
//! fiecare, și formularul pentru unul nou. Parola apare doar ca buline și se
//! păstrează doar ca hash argon2 (vezi `swell-server`).

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled,
    Window, div, px, rgb,
};
use swell_server::Account;

use crate::controls::section_box;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::settings_parts::{field_block, heading, outline_button};
use crate::settings_server::note;
use crate::swell::Swell;
use crate::text_input::text_field;
use crate::theme::{SURFACE, TEXT_MUTED};

pub fn accounts_section(swell: &Swell, window: &Window, cx: &mut Context<Swell>) -> Div {
    let server = &swell.home_server;
    let mut section = div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(heading("Conturi"));
    if server.accounts.is_empty() {
        section = section.child(note(
            "Niciun cont încă. Fă unul ca să poți intra din browser.",
        ));
    }
    for (index, account) in server.accounts.iter().enumerate() {
        section = section.child(account_row(index, account, cx));
    }
    section.child(new_account(swell, window, cx))
}

fn account_row(index: usize, account: &Account, cx: &mut Context<Swell>) -> Stateful<Div> {
    let id = account.id;
    // Id-ul butonului e același pe fiecare rând; rândul are id-ul lui, deci nu se încurcă.
    let remove = outline_button("settings-server-remove", "Șterge", 36.).on_press(cx.listener(
        move |swell, _: &ClickEvent, _, cx| {
            swell.remove_server_account(id);
            cx.notify();
        },
    ));
    let name = div()
        .flex_1()
        .text_size(px(16.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(account.name.clone());
    section_box()
        .id(("settings-server-account", index))
        .flex_row()
        .items_center()
        .child(name)
        .child(remove)
}

fn new_account(swell: &Swell, window: &Window, cx: &mut Context<Swell>) -> Div {
    let server = &swell.home_server;
    let name = text_field(
        "settings-server-name",
        &server.name,
        tr("de exemplu Ana"),
        |s| &mut s.home_server.name,
        window,
        cx,
    );
    let password = text_field(
        "settings-server-password",
        &server.password,
        tr("cel puțin 8 caractere"),
        |s| &mut s.home_server.password,
        window,
        cx,
    );
    let add = outline_button("settings-server-add", "Adaugă cont", 44.).on_press(cx.listener(
        |swell, _: &ClickEvent, _, cx| {
            swell.add_server_account();
            cx.notify();
        },
    ));
    let fields = div()
        .flex()
        .gap(px(10.))
        .items_end()
        .child(field_block("Nume", name.bg(rgb(SURFACE)), None).flex_1())
        .child(field_block("Parolă", password.bg(rgb(SURFACE)), None).flex_1())
        .child(add);
    let mut form = div().flex().flex_col().gap(px(10.)).child(fields);
    if let Some(notice) = server.notice {
        form = form.child(
            div()
                .text_size(px(14.))
                .text_color(rgb(TEXT_MUTED))
                .child(tr(notice)),
        );
    }
    form
}
