//! Pastilele albumelor de pe ecranul Poze: câte una pentru fiecare album, cu
//! numărul de poze lângă nume, odată ce metadatele albumului au sosit.

use gpui::{ClickEvent, Context, Div, FontWeight, ParentElement, Styled, div, px, rgb};

use crate::chip::chip;
use crate::focus_press::OnPress;
use crate::noctura::Noctura;
use crate::photos::PhotosState;

/// Numele lungi („Beach Haven: the great seashore…”) se taie, ca rândul să rămână scurt.
const NAME_MOST: usize = 28;

pub fn album_chips(state: &PhotosState, cx: &mut Context<Noctura>) -> Div {
    let mut row = div().flex().flex_wrap().gap(px(10.));
    for (index, album) in state.albums.iter().enumerate() {
        let active = index == state.album;
        let count_color = match active {
            true => 0x4A536B,
            false => 0x8A93AA,
        };
        let pick = cx.listener(move |noctura, _: &ClickEvent, _, cx| noctura.pick_album(index, cx));
        let mut pill = chip(("album", index), short_name(&album.title), active)
            .h(px(40.))
            .gap(px(8.))
            .font_weight(FontWeight::SEMIBOLD)
            .on_press(pick);
        if let Some(meta) = &album.meta {
            pill = pill.child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(count_color))
                    .child(meta.photos.len().to_string()),
            );
        }
        row = row.child(pill);
    }
    row
}

fn short_name(title: &str) -> String {
    let mut name = String::new();
    for letter in title.chars() {
        // Partea de după „:” e de obicei o explicație, nu numele.
        if letter == ':' || name.chars().count() >= NAME_MOST {
            break;
        }
        name.push(letter);
    }
    name.trim().to_string()
}
