//! Replica din previzualizare când modul Pro e pornit: fontul, mărimea, culorile
//! cu transparență, aldin/cursiv, caseta și înălțimea, ca în mpv. Conturul și
//! umbra nu au pereche în GPUI, așa că se văd doar în film.

use gpui::{Div, FontWeight, ParentElement, Styled, div, px, rgba};

use crate::lang::tr;
use crate::subs_pro::SubPro;

/// Înălțimea cadrului din previzualizare, în pixeli.
pub const FRAME: f32 = 200.;

/// Replica și cât de sus stă (distanța de la marginea de jos a cadrului).
pub fn pro_line(pro: &SubPro) -> (Div, f32) {
    let mut line = div()
        .px(px(8.))
        .py(px(2.))
        .text_size(px(20. * pro.size / 100.))
        .text_color(rgba(with_alpha(pro.text, pro.text_opacity)))
        .child(tr("Așa vor arăta subtitrările în film."));
    if !pro.font.is_empty() {
        line = line.font_family(pro.font.clone());
    }
    line = match pro.bold {
        true => line.font_weight(FontWeight::BOLD),
        false => line.font_weight(FontWeight::MEDIUM),
    };
    if pro.italic {
        line = line.italic();
    }
    if pro.boxed {
        line = line.bg(rgba(with_alpha(pro.back, pro.back_opacity)));
    }
    // Jos rămân 16 px ca în modul simplu; înălțimea e procent din cadru.
    let bottom = 16. + FRAME * pro.lift / 100.;
    (line, bottom)
}

/// 0xRRGGBB și procentul de opacitate devin 0xRRGGBBAA, cum vrea `rgba`.
fn with_alpha(color: u32, opacity: f32) -> u32 {
    let alpha = (opacity.clamp(0., 100.) / 100. * 255.).round() as u32;
    (color & 0xFFFFFF) << 8 | alpha
}
