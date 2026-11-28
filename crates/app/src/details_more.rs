//! Câte variante se văd odată în fereastra de detalii și butonul „Arată încă”
//! de sub ele. Torrentio dă și peste 200 de variante pentru un film cunoscut;
//! GPUI le așază din nou pe toate la fiecare cadru de derulare, iar cu toate odată
//! fereastra se mișcă sacadat. Cele mai bune sunt oricum primele.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Stateful, Styled, div, px, rgb,
};

use crate::details_versions::BOX;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::theme::TEXT;
use crate::versions::Versions;

/// Destule cât să aibă omul de unde alege, puține cât să nu se simtă la derulare.
const ROWS: usize = 30;

pub fn shown_rows(versions: &Versions) -> usize {
    ROWS + versions.extra
}

/// `left`: câte variante n-au încăput încă în listă.
pub fn more_button(left: usize, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let more = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        if let Some(state) = &mut noctura.details {
            state.versions.extra += ROWS;
        }
        cx.notify();
    });
    div()
        .id("details-versions-more")
        .py(px(12.))
        .flex()
        .justify_center()
        .rounded(px(10.))
        .bg(rgb(BOX))
        .cursor_pointer()
        .text_size(px(14.))
        .text_color(rgb(TEXT))
        .child(format!("{} · {left}", tr("Arată încă")))
        .on_press(more)
}
