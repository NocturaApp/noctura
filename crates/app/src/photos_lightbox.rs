//! Vizualizatorul de poze: poza aleasă, mare, peste toată fereastra, cu săgeți
//! pentru poza anterioară și următoare. Se închide cu X, cu Escape sau la click
//! pe fundal; săgețile de pe tastatură schimbă și ele poza. Cât poza mare se
//! descarcă, se vede miniatura ei (`photos_picture.rs`).

use gpui::{
    ClickEvent, Context, Deferred, Div, InteractiveElement, KeyDownEvent, MouseButton,
    MouseDownEvent, ParentElement, Styled, Window, div, px,
};

use crate::anim::{fade, slide_in};
use crate::focus_press::OnPress;
use crate::noctura::Noctura;
use crate::overlay::{backdrop, window_layer};
use crate::photo_full::{full_key, full_size};
use crate::photos::PhotosState;
use crate::photos_albums::Album;
use crate::photos_lightbox_parts::{round_button, top_bar};
use crate::photos_meta::{AlbumMeta, PhotoFile};
use crate::photos_picture::picture;
use crate::photos_words::{photo_facts, photo_name};

pub fn lightbox(
    state: &PhotosState,
    album: &Album,
    photo: &PhotoFile,
    window: &Window,
    cx: &mut Context<Noctura>,
) -> Deferred {
    let close = cx.listener(|noctura, _: &MouseDownEvent, _, cx| {
        noctura.photos.open = None;
        cx.notify();
    });
    let keys = cx.listener(|noctura, event: &KeyDownEvent, _, cx| {
        match event.keystroke.key.as_str() {
            "escape" => noctura.photos.open = None,
            "left" => noctura.photo_step(false, cx),
            "right" => noctura.photo_step(true, cx),
            _ => return,
        }
        cx.notify();
    });
    let pixels = full_size(&full_key(&album.id, &photo.name));
    let facts = match &album.meta {
        Some(meta) => photo_facts(meta, photo, pixels),
        None => photo_facts(&AlbumMeta::default(), photo, pixels),
    };

    let layer = backdrop(window, 0x000000F2)
        .id("photos-lightbox")
        .track_focus(&state.focus)
        .on_key_down(keys)
        .on_mouse_down(MouseButton::Left, close)
        .flex()
        .flex_col()
        .child(top_bar(&photo_name(photo), facts, window, cx))
        .child(stage(state, album, photo, window, cx));
    window_layer(
        3,
        div().child(fade("photos-backdrop", 200, div().child(layer))),
    )
}

/// Poza între cele două săgeți. Animația are cheia indexului, ca fiecare poză
/// nouă să intre din partea spre care s-a mers.
fn stage(
    state: &PhotosState,
    album: &Album,
    photo: &PhotoFile,
    window: &Window,
    cx: &mut Context<Noctura>,
) -> Div {
    let index = state.open.unwrap_or(0);
    let prev = cx.listener(|noctura, _: &ClickEvent, _, cx| noctura.photo_step(false, cx));
    let next = cx.listener(|noctura, _: &ClickEvent, _, cx| noctura.photo_step(true, cx));
    let (width, height) = photo_size(window);
    let picture = picture(state, album, photo, width, height);

    div()
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(16.))
        .px(px(32.))
        .pb(px(40.))
        .child(round_button("photo-prev", "chevron-left", 56., 22.).on_press(prev))
        .child(slide_in(("photo-big", index), 48. * state.from, picture))
        .child(round_button("photo-next", "chevron-right", 56., 22.).on_press(next))
}

/// Rama pozei are cel mult 900 de pixeli lățime și 620 înălțime și se micșorează
/// odată cu fereastra, păstrându-și forma de 16:9; poza încape în ea întreagă.
fn photo_size(window: &Window) -> (f32, f32) {
    let view = window.viewport_size();
    // Lângă poză stau săgețile (2 × 56), spațiile dintre ele și marginile laterale.
    let mut width = (f32::from(view.width) - 208.).min(900.);
    let mut height = width * 9. / 16.;
    // Deasupra e bara cu numele (88), dedesubt o margine de 40.
    let room = (f32::from(view.height) - 128.).min(620.);
    if height > room {
        height = room;
        width = height * 16. / 9.;
    }
    (width, height)
}
