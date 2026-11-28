//! Fila „Redare” din Setări: calitatea imaginii (`settings_quality.rs`), apoi cum arată subtitrările în player (mărime,
//! culoare, fundal, poziție), cu o previzualizare deasupra. Stă în Setări, nu în
//! player: se alege o dată și ține pentru toate filmele (`subs_style.rs`).
//! Limba se alege din player, pentru fiecare film.

use gpui::{Context, Div, ParentElement, Styled, div, px, rgb};

use crate::lang::tr;
use crate::noctura::Noctura;
use crate::settings_parts::{NOTE, heading};
use crate::settings_quality::quality_section;
use crate::settings_subtitles_parts::{choice_row, preview};
use crate::subs_style::{Part, SubStyle};

/// Partea, numele rândului și un număr pentru id-urile butoanelor lui.
const ROWS: [(Part, &str, usize); 4] = [
    (Part::Size, "Mărime", 0),
    (Part::Color, "Culoare", 1),
    (Part::Back, "Fundal", 2),
    (Part::Place, "Poziție", 3),
];

pub fn subtitles_tab(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let style = noctura.prefs.subs_style;
    let mut tab = div()
        .flex()
        .flex_col()
        .gap(px(18.))
        .child(quality_section(noctura, cx))
        .child(div().h(px(12.)))
        .child(heading("Aspectul subtitrărilor"))
        .child(preview(style));
    for (part, name, number) in ROWS {
        tab = tab.child(choice_row(part, name, number, style, cx));
    }
    tab.child(
        div()
            .text_size(px(13.))
            .text_color(rgb(NOTE))
            .child(tr(
                "Cât se văd comenzile playerului, subtitrările urcă deasupra lor. Limba o alegi din player, de la butonul de subtitrări.",
            )),
    )
}

impl Noctura {
    /// Schimbă alegerea și o arată pe loc dacă un film rulează în spate.
    pub fn set_sub_style(&mut self, part: Part, choice: usize) {
        self.prefs.subs_style.set(part, choice);
        let style: SubStyle = self.prefs.subs_style;
        if let Some(player) = &self.player
            && let Some(video) = &player.video
        {
            video.style_subtitles(style);
        }
    }
}
