//! Vizualizatorul de poze: poza aleasă, mare, peste toată fereastra, cu săgeți
//! pentru poza anterioară și următoare. Se închide cu X, cu Escape sau la click
//! pe fundal; săgețile de pe tastatură schimbă și ele poza.

use gpui::{
    ClickEvent, Context, Deferred, Div, InteractiveElement, KeyDownEvent, MouseButton,
    MouseDownEvent, ObjectFit, ParentElement, Styled, StyledImage, Window, div, img, px,
};

use crate::anim::{fade, slide_in};
use crate::catalog::art_path;
use crate::focus_press::OnPress;
use crate::overlay::{backdrop, window_layer};
use crate::photos::PhotosState;
use crate::photos_data::{Album, Photo};
use crate::photos_lightbox_parts::{round_button, top_bar};
use crate::swell::Swell;

pub fn lightbox(
    state: &PhotosState,
    album: &Album,
    photo: &Photo,
    window: &Window,
    cx: &mut Context<Swell>,
) -> Deferred {
    let close = cx.listener(|swell, _: &MouseDownEvent, _, cx| {
        swell.photos.open = None;
        cx.notify();
    });
    let keys = cx.listener(|swell, event: &KeyDownEvent, _, cx| {
        match event.keystroke.key.as_str() {
            "escape" => swell.photos.open = None,
            "left" => swell.photos.step(false),
            "right" => swell.photos.step(true),
            _ => return,
        }
        cx.notify();
    });

    let layer = backdrop(window, 0x000000F2)
        .id("photos-lightbox")
        .track_focus(&state.focus)
        .on_key_down(keys)
        .on_mouse_down(MouseButton::Left, close)
        .flex()
        .flex_col()
        .child(top_bar(&photo.name, album.caption, window, cx))
        .child(stage(state, photo, window, cx));
    window_layer(
        3,
        div().child(fade("photos-backdrop", 200, div().child(layer))),
    )
}

/// Poza între cele două săgeți. Animația are cheia indexului, ca fiecare poză
/// nouă să intre din partea spre care s-a mers.
fn stage(state: &PhotosState, photo: &Photo, window: &Window, cx: &mut Context<Swell>) -> Div {
    let index = state.open.unwrap_or(0);
    let prev = cx.listener(|swell, _: &ClickEvent, _, cx| {
        swell.photos.step(false);
        cx.notify();
    });
    let next = cx.listener(|swell, _: &ClickEvent, _, cx| {
        swell.photos.step(true);
        cx.notify();
    });
    let (width, height) = photo_size(window);
    // `occlude`: click-ul pe poză nu ajunge la fundal, care ar închide vizualizatorul.
    let picture = div()
        .w(px(width))
        .h(px(height))
        .overflow_hidden()
        .rounded(px(8.))
        .occlude()
        .child(
            img(art_path(photo.art))
                .size_full()
                .rounded(px(8.))
                .object_fit(ObjectFit::Cover),
        );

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

/// Poza are cel mult 900 de pixeli lățime și 620 înălțime și se micșorează
/// odată cu fereastra, păstrându-și forma de 16:9.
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
