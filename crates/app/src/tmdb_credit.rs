//! Mențiunea cerută de TMDB în aplicație: de unde vin titlurile și descrierile
//! traduse și că TMDB nu ne aprobă. Stă sub sursele din Setări.

use gpui::{Div, ParentElement, Styled, div, px, rgb};

use crate::lang::tr;
use crate::theme::TEXT_MUTED;

pub fn tmdb_credit() -> Div {
    div()
        .text_size(px(13.))
        .text_color(rgb(TEXT_MUTED))
        .child(tr(
            "Titlurile și descrierile în limba ta vin de la TMDB. Noctura folosește API-ul TMDB, dar nu e aprobată sau certificată de TMDB.",
        ))
}
