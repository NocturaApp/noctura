//! Bucățile care se repetă pe filele din Setări: titlul unei secțiuni, eticheta
//! de deasupra unui câmp, avertismentul galben și butonul conturat (rândul cu
//! comutator e în `settings_switch_row.rs`). Stau aici ca toate filele să arate la fel.

use gpui::{Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div, px, rgb};

use crate::lang::tr;
use crate::theme::{TEXT, TEXT_MUTED};

/// Linia subțire dintre rânduri și marginea filelor.
pub const LINE: u32 = 0x2A3247;
/// Conturul butoanelor și al opțiunilor nealese.
pub const RING: u32 = 0x384159;
/// Textul cel mai discret: note de subsol, explicații scurte.
pub const NOTE: u32 = 0x8A93AA;
pub const AMBER: u32 = 0xF5C46B;
pub const AMBER_BG: u32 = 0x2A1E10;
/// Fundalul verde-închis al mesajelor liniștitoare („Ești protejat”).
pub const CALM_BG: u32 = 0x0E2228;
pub const CALM_TEXT: u32 = 0xB5EDE7;

/// Ajutoarele de aici traduc singure textul primit, ca apelanții să le dea
/// doar textul românesc.
pub fn heading(text: &'static str) -> Div {
    div()
        .text_size(px(20.))
        .font_weight(FontWeight::BOLD)
        .child(tr(text))
}

/// Eticheta de deasupra unui câmp de text și, opțional, o notă dedesubt.
pub fn field_block(label: &'static str, field: Stateful<Div>, note: Option<&'static str>) -> Div {
    let block = div()
        .px(px(4.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .text_size(px(14.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(TEXT_MUTED))
                .child(tr(label)),
        )
        .child(field);
    match note {
        Some(text) => block.child(
            div()
                .text_size(px(13.))
                .text_color(rgb(NOTE))
                .child(tr(text)),
        ),
        None => block,
    }
}

/// Avertismentul galben, pentru alegerile care te lasă vizibil.
pub fn warning(text: &'static str) -> Div {
    warning_line(tr(text).to_string())
}

/// La fel, pentru un text deja tradus, cu un folder sau o cifră în el.
pub fn warning_line(text: String) -> Div {
    div()
        .px(px(16.))
        .py(px(14.))
        .rounded(px(10.))
        .bg(rgb(AMBER_BG))
        .text_color(rgb(AMBER))
        .text_size(px(14.))
        .child(text)
}

/// Buton fără fundal, doar cu contur; acțiunile secundare.
pub fn outline_button(id: &'static str, label: &'static str, height: f32) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .h(px(height))
        .px(px(18.))
        .flex()
        .items_center()
        .rounded(px(8.))
        .border_1()
        .border_color(rgb(RING))
        .text_size(px(14.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(TEXT))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x1F2638)))
        .child(tr(label))
}
