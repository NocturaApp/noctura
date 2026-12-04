//! Alegerea unei culori în modul Pro: butonul arată culoarea de acum și codul ei;
//! un click deschide dedesubt paleta (24 de culori) și un câmp pentru orice cod
//! „#RRGGBB”. Câmpul e unul singur, refolosit de culoarea deschisă.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Stateful, Styled, Window, div, px,
    rgb,
};

use crate::focus_press::OnPress;
use crate::noctura::Noctura;
use crate::settings::ProPanel;
use crate::settings_parts::RING;
use crate::subs_pro::parse_hex;
use crate::subs_pro_parts::Paint;
use crate::text_input::text_field;
use crate::theme::{ACCENT, SURFACE, TEXT};

/// Id-ul câmpului cu codul culorii, pentru `text_changed`.
pub const HEX_FIELD: &str = "subs-pro-hex";

const PALETTE: [u32; 24] = [
    0xFFFFFF, 0xD9D9D9, 0xA6A6A6, 0x737373, 0x404040, 0x000000, 0xFFE14D, 0xFFC107, 0xFF9800,
    0xFF5722, 0xF44336, 0xE91E63, 0xFF80AB, 0xCE93D8, 0x9C27B0, 0x673AB7, 0x3F51B5, 0x2196F3,
    0x81D4FA, 0x00BCD4, 0x009688, 0x4CAF50, 0x8BC34A, 0xCDDC39,
];

pub fn color_button(paint: Paint, noctura: &Noctura, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let color = paint.get(&noctura.prefs.subs_pro);
    let open = noctura.settings.sub_panel == Some(ProPanel::Paint(paint));
    let press = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
        noctura.open_paint(paint);
        cx.notify();
    });
    let ring = match open {
        true => ACCENT,
        false => RING,
    };
    div()
        .id(("subs-pro-color", paint as usize))
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(10.))
        .py(px(6.))
        .rounded(px(8.))
        .border_2()
        .border_color(rgb(ring))
        .bg(rgb(SURFACE))
        .cursor_pointer()
        .on_press(press)
        .child(swatch(color, 22.))
        .child(
            div()
                .text_size(px(14.))
                .text_color(rgb(TEXT))
                .child(format!("#{color:06X}")),
        )
}

/// Paleta și câmpul cu cod, sub rândul culorii deschise.
pub fn color_panel(
    paint: Paint,
    noctura: &Noctura,
    window: &Window,
    cx: &mut Context<Noctura>,
) -> Div {
    // 12 culori pe rând: 12 × 28 px plus 11 goluri de 8 px, ca paleta să fie două rânduri pline.
    let mut grid = div().flex().flex_wrap().gap(px(8.)).w(px(424.));
    for (index, color) in PALETTE.into_iter().enumerate() {
        let press = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
            noctura.set_paint(paint, color);
            cx.notify();
        });
        let cell = div()
            .id(("subs-pro-swatch", index))
            .cursor_pointer()
            .on_press(press);
        grid = grid.child(cell.child(swatch(color, 28.)));
    }
    let field = text_field(
        HEX_FIELD,
        &noctura.settings.sub_hex,
        "#FFFFFF",
        |s| &mut s.settings.sub_hex,
        window,
        cx,
    );
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .pl(px(180.))
        .child(grid)
        .child(div().w(px(160.)).child(field))
}

fn swatch(color: u32, size: f32) -> Div {
    div()
        .size(px(size))
        .rounded(px(6.))
        .bg(rgb(color))
        .border_1()
        .border_color(rgb(0x5A6380))
}

impl Noctura {
    /// Deschide paleta culorii (sau o închide, la al doilea click) și pune codul ei în câmp.
    fn open_paint(&mut self, paint: Paint) {
        let panel = Some(ProPanel::Paint(paint));
        if self.settings.sub_panel == panel {
            self.settings.sub_panel = None;
            return;
        }
        self.settings.sub_panel = panel;
        self.settings.sub_hex.text = format!("#{:06X}", paint.get(&self.prefs.subs_pro));
    }

    fn set_paint(&mut self, paint: Paint, color: u32) {
        paint.set(&mut self.prefs.subs_pro, color);
        self.settings.sub_hex.text = format!("#{color:06X}");
        self.restyle_subtitles();
    }

    /// Un cod întreg scris în câmp se aplică pe loc; unul pe jumătate se ignoră.
    pub fn hex_typed(&mut self) {
        let Some(ProPanel::Paint(paint)) = self.settings.sub_panel else {
            return;
        };
        if let Some(color) = parse_hex(&self.settings.sub_hex.text) {
            paint.set(&mut self.prefs.subs_pro, color);
            self.restyle_subtitles();
        }
    }
}
