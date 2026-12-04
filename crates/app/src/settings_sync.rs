//! Sincronizarea dispozitivului, pe fila „Server acasă”: cât nu e legat (sau
//! serverul l-a scos), formularul cu adresa și codul (`settings_sync_form.rs`);
//! la o legare nouă, întrebarea despre profilurile de aici; după legare,
//! serverul, cu „Sincronizează acum” și „Dezleagă”.

use gpui::{ClickEvent, Context, Div, FontWeight, ParentElement, Styled, Window, div, px, rgb};

use crate::controls::section_box;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::settings_parts::{heading, outline_button};
use crate::settings_server::note;
use crate::settings_sync_form::link_form;
use crate::theme::TEXT_MUTED;

pub fn sync_section(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let sync = &noctura.sync;
    let mut section = div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(heading("Sincronizare între dispozitive"))
        .child(note(
            "Toate profilurile, cu unde ați rămas, Lista mea și gusturile, ajung pe toate dispozitivele legate de același server. Pe server cere un cod pentru un dispozitiv nou și scrie-l aici.",
        ));
    section = match (sync.joining.is_some(), sync.state.token.is_empty()) {
        (true, _) => section.child(join_question(cx)),
        (false, true) => section.child(link_form(noctura, window, cx)),
        (false, false) => section.child(linked_box(noctura, cx)),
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
    let who = div()
        .flex_1()
        .text_size(px(16.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(format!("{} {}", tr("Legat de"), noctura.sync.state.server));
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

fn join_question(cx: &mut Context<Noctura>) -> Div {
    let question = div()
        .text_size(px(16.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(tr(
            "Serverul are deja profiluri. Ce faci cu cele de pe acest dispozitiv?",
        ));
    let merge = outline_button("settings-sync-merge", "Unește după nume", 40.).on_press(
        cx.listener(|noctura, _: &ClickEvent, window, cx| noctura.choose_join(true, window, cx)),
    );
    let only = outline_button(
        "settings-sync-server-only",
        "Doar profilurile serverului",
        40.,
    )
    .on_press(
        cx.listener(|noctura, _: &ClickEvent, window, cx| noctura.choose_join(false, window, cx)),
    );
    let buttons = div().flex().gap(px(10.)).child(merge).child(only);
    section_box()
        .gap(px(10.))
        .child(question)
        .child(note(
            "Unește: un profil de aici cu același nume ca unul de pe server devine unul singur, cu tot ce s-a văzut în ambele. Doar serverul: profilurile de aici se ascund, dar nu se șterg.",
        ))
        .child(buttons)
}
