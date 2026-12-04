//! Sincronizarea profilului, pe fila „Server acasă”: cât profilul nu e legat (sau
//! sesiunea a expirat), formularul cu adresa serverului, numele și parola; după
//! legare, contul și serverul, cu „Sincronizează acum” și „Dezleagă”.

use gpui::{ClickEvent, Context, Div, FontWeight, ParentElement, Styled, Window, div, px, rgb};

use crate::controls::section_box;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::settings_parts::{field_block, heading, outline_button};
use crate::settings_server::note;
use crate::text_input::text_field;
use crate::theme::{SURFACE, TEXT_MUTED};

pub fn sync_section(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let sync = &noctura.sync;
    let mut section = div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(heading("Sincronizare între dispozitive"))
        .child(note(
            "Unde ai rămas, Lista mea și gusturile profilului acestuia ajung pe celelalte dispozitive legate de același cont. Serverul poate fi pe orice calculator din casă sau pe Tailscale.",
        ));
    section = match sync.state.session.is_empty() {
        true => section.child(link_form(noctura, window, cx)),
        false => section.child(linked_box(noctura, cx)),
    };
    if let Some(notice) = sync.notice {
        let line = div()
            .text_size(px(14.))
            .text_color(rgb(TEXT_MUTED))
            .child(tr(notice));
        section = section.child(line);
    }
    section
}

fn linked_box(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let state = &noctura.sync.state;
    let who = div()
        .flex_1()
        .text_size(px(16.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(format!(
            "{} {} · {}",
            tr("Legat ca"),
            state.name,
            state.server
        ));
    let now = outline_button("settings-sync-now", "Sincronizează acum", 36.).on_press(cx.listener(
        |noctura, _: &ClickEvent, _, cx| {
            if !noctura.sync.busy {
                noctura.sync_now(cx);
            }
            cx.notify();
        },
    ));
    let unlink = outline_button("settings-sync-unlink", "Dezleagă", 36.).on_press(cx.listener(
        |noctura, _: &ClickEvent, _, cx| {
            noctura.unlink_sync();
            cx.notify();
        },
    ));
    section_box()
        .flex_row()
        .items_center()
        .gap(px(10.))
        .child(who)
        .child(now)
        .child(unlink)
}

fn link_form(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let sync = &noctura.sync;
    let server = text_field(
        "settings-sync-server",
        &sync.server,
        tr("de exemplu 192.168.1.5"),
        |s| &mut s.sync.server,
        window,
        cx,
    );
    let name = text_field(
        "settings-sync-name",
        &sync.name,
        tr("de exemplu Ana"),
        |s| &mut s.sync.name,
        window,
        cx,
    );
    let password = text_field(
        "settings-sync-password",
        &sync.password,
        "",
        |s| &mut s.sync.password,
        window,
        cx,
    );
    let link = outline_button("settings-sync-link", "Leagă", 44.).on_press(cx.listener(
        |noctura, _: &ClickEvent, _, cx| {
            noctura.link_sync(cx);
            cx.notify();
        },
    ));
    div()
        .flex()
        .gap(px(10.))
        .items_end()
        .child(field_block("Server", server.bg(rgb(SURFACE)), None).flex_1())
        .child(field_block("Nume", name.bg(rgb(SURFACE)), None).flex_1())
        .child(field_block("Parolă", password.bg(rgb(SURFACE)), None).flex_1())
        .child(link)
}
