//! Rândurile modului Pro din fila „Redare”, ca în VLC: font, mărime, stil,
//! culori cu transparență, contur, umbră, casetă și înălțime. Un singur panou
//! (paleta unei culori sau lista de fonturi) e deschis odată, sub rândul lui,
//! ca pagina să nu se umple de liste.

use gpui::{ClickEvent, Context, Div, ParentElement, Styled, Window, div, px};

use crate::focus_press::OnPress;
use crate::noctura::Noctura;
use crate::settings::ProPanel;
use crate::settings_parts::outline_button;
use crate::settings_subs_color::{color_button, color_panel};
use crate::settings_subs_controls::{pro_row, stepper, toggle};
use crate::settings_subs_fonts::{font_button, font_panel};
use crate::subs_pro::SubPro;
use crate::subs_pro_parts::{Num, Paint};

pub fn pro_section(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let pro = &noctura.prefs.subs_pro;
    let style = div()
        .flex()
        .gap(px(8.))
        .child(toggle("subs-pro-bold", "Aldin", pro.bold, flip_bold, cx))
        .child(toggle(
            "subs-pro-italic",
            "Cursiv",
            pro.italic,
            flip_italic,
            cx,
        ));
    let mut rows = div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(pro_row("Font", font_button(noctura, cx)))
        .child(panel_if(noctura, ProPanel::Font, window, cx))
        .child(pro_row("Mărime", stepper(Num::Size, noctura, cx)))
        .child(pro_row("Stil", style))
        .child(paint_row(
            "Culoarea textului",
            Paint::Text,
            Some(Num::TextOpacity),
            noctura,
            cx,
        ))
        .child(panel_if(noctura, ProPanel::Paint(Paint::Text), window, cx))
        .child(paint_row(
            "Contur",
            Paint::Outline,
            Some(Num::OutlineSize),
            noctura,
            cx,
        ))
        .child(panel_if(
            noctura,
            ProPanel::Paint(Paint::Outline),
            window,
            cx,
        ))
        .child(paint_row(
            "Umbră",
            Paint::Shadow,
            Some(Num::ShadowSize),
            noctura,
            cx,
        ))
        .child(panel_if(
            noctura,
            ProPanel::Paint(Paint::Shadow),
            window,
            cx,
        ));
    let boxed = toggle(
        "subs-pro-boxed",
        "Casetă în spatele textului",
        pro.boxed,
        flip_boxed,
        cx,
    );
    rows = rows.child(pro_row("Fundal", boxed));
    if pro.boxed {
        rows = rows
            .child(paint_row(
                "Culoarea casetei",
                Paint::Back,
                Some(Num::BackOpacity),
                noctura,
                cx,
            ))
            .child(panel_if(noctura, ProPanel::Paint(Paint::Back), window, cx));
    }
    let reset = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        noctura.prefs.subs_pro = SubPro {
            on: true,
            ..SubPro::default()
        };
        noctura.settings.sub_panel = None;
        noctura.restyle_subtitles();
        cx.notify();
    });
    rows.child(pro_row("Înălțime", stepper(Num::Lift, noctura, cx)))
        .child(
            div()
                .flex()
                .child(outline_button("subs-pro-reset", "Resetează", 40.).on_press(reset)),
        )
}

/// Butonul culorii și, lângă el, numărul care merge cu ea (transparența sau grosimea).
fn paint_row(
    name: &'static str,
    paint: Paint,
    num: Option<Num>,
    noctura: &Noctura,
    cx: &mut Context<Noctura>,
) -> Div {
    let mut controls = div()
        .flex()
        .items_center()
        .gap(px(16.))
        .child(color_button(paint, noctura, cx));
    if let Some(num) = num {
        controls = controls.child(stepper(num, noctura, cx));
    }
    pro_row(name, controls)
}

/// Panoul deschis stă sub rândul lui; celelalte rânduri nu primesc nimic.
fn panel_if(noctura: &Noctura, panel: ProPanel, window: &Window, cx: &mut Context<Noctura>) -> Div {
    if noctura.settings.sub_panel != Some(panel) {
        return div();
    }
    match panel {
        ProPanel::Font => font_panel(noctura, window, cx),
        ProPanel::Paint(paint) => color_panel(paint, noctura, window, cx),
    }
}

fn flip_bold(noctura: &mut Noctura) {
    noctura.prefs.subs_pro.bold = !noctura.prefs.subs_pro.bold;
}

fn flip_italic(noctura: &mut Noctura) {
    noctura.prefs.subs_pro.italic = !noctura.prefs.subs_pro.italic;
}

fn flip_boxed(noctura: &mut Noctura) {
    noctura.prefs.subs_pro.boxed = !noctura.prefs.subs_pro.boxed;
}

impl Noctura {
    /// Arată pe loc reglajele noi, dacă un film rulează în spatele Setărilor.
    pub fn restyle_subtitles(&self) {
        if let Some(player) = &self.player
            && let Some(video) = &player.video
        {
            video.style_subtitles(self.prefs.subs_style, &self.prefs.subs_pro);
        }
    }
}
