//! Rândul mărunt de sub o variantă: seederii, mărimea, sursa și limbile, cu un
//! punct între ele. Separat de `details_stream_row.rs`, ca fișierele să rămână scurte.

use gpui::{Div, ParentElement, Styled, div, px, rgb};

use crate::lang::tr;
use crate::theme::SAFE;
use crate::version_look::Look;
use crate::versions::Version;

const MUTED: u32 = 0x8A93AA;
/// Câte steaguri încap înainte de „+3”.
const FLAGS: usize = 5;

pub fn facts(parts: &Look) -> Div {
    let mut words: Vec<String> = Vec::new();
    if !parts.seeders.is_empty() {
        words.push(tr("{} seederi").replace("{}", &parts.seeders));
    }
    for text in [&parts.size, &parts.provider, &parts.extra] {
        if !text.is_empty() {
            words.push(text.clone());
        }
    }
    if !parts.flags.is_empty() {
        words.push(flags(&parts.flags));
    }
    div()
        .truncate()
        .text_size(px(13.))
        .text_color(rgb(MUTED))
        .child(words.join("  ·  "))
}

fn flags(all: &[String]) -> String {
    let mut shown: Vec<String> = all.iter().take(FLAGS).cloned().collect();
    if all.len() > FLAGS {
        shown.push(format!("+{}", all.len() - FLAGS));
    }
    shown.join(" ")
}

/// Add-on-ul, în dreapta; la varianta aleasă, și „Aleasă de tine”.
pub fn addon_name(version: &Version, chosen: bool) -> Div {
    let column = div()
        .flex_none()
        .flex()
        .flex_col()
        .items_end()
        .gap(px(2.))
        .text_size(px(12.))
        .text_color(rgb(MUTED))
        .child(version.addon.clone());
    match chosen {
        true => column.child(div().text_color(rgb(SAFE)).child(tr("Aleasă de tine"))),
        false => column,
    }
}
