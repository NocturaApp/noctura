//! Formularul de legare: adresa serverului și codul cerut pe server. Pe
//! calculatorul care ține serverul nu e nevoie de cod: „Leagă acest calculator”
//! îl face și îl folosește singur (`noctura_sync_link.rs`).

use gpui::{ClickEvent, Context, Div, ParentElement, Styled, Window, div, px, rgb};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::settings_parts::{field_block, outline_button};
use crate::text_input::text_field;
use crate::theme::SURFACE;

pub fn link_form(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let sync = &noctura.sync;
    let server = text_field(
        "settings-sync-server",
        &sync.server,
        tr("de exemplu 192.168.1.5"),
        |s| &mut s.sync.server,
        window,
        cx,
    );
    let code = text_field(
        "settings-sync-code",
        &sync.code,
        tr("de exemplu ABCD-EFGH"),
        |s| &mut s.sync.code,
        window,
        cx,
    );
    let link = outline_button("settings-sync-link", "Leagă", 44.).on_press(cx.listener(
        |noctura, _: &ClickEvent, _, cx| {
            noctura.link_sync(cx);
            cx.notify();
        },
    ));
    let form = div()
        .flex()
        .gap(px(10.))
        .items_end()
        .child(field_block("Server", server.bg(rgb(SURFACE)), None).flex_1())
        .child(field_block("Cod", code.bg(rgb(SURFACE)), None).flex_1())
        .child(link);
    if noctura.home_server.running.is_none() {
        return form;
    }
    let here = outline_button("settings-sync-here", "Leagă acest calculator", 40.).on_press(
        cx.listener(|noctura, _: &ClickEvent, _, cx| {
            noctura.link_here(false, cx);
            cx.notify();
        }),
    );
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(form)
        .child(div().flex().child(here))
}
