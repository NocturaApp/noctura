//! Grila pozelor dintr-un album: rânduri de câte cinci casete, care apar una
//! după alta. Click pe o casetă deschide poza mare în vizualizator.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ObjectFit, ParentElement, Stateful, Styled,
    StyledImage, Window, div, img, px, relative, rgb, rgba,
};

use crate::anim::fade_up_after;
use crate::catalog::art_path;
use crate::focus_press::OnPress;
use crate::photos_data::Photo;
use crate::swell::Swell;
use crate::theme::{ACCENT, SURFACE};

const COLUMNS: usize = 5;
const GAP: f32 = 8.;
const RADIUS: f32 = 6.;

/// `key` deosebește albumele și vizitele între ele, ca animația să pornească din nou.
pub fn photo_grid(key: usize, list: &[Photo], window: &Window, cx: &mut Context<Swell>) -> Div {
    // `grid()` din GPUI nu desenează nimic, așa că așezăm rânduri de câte cinci.
    // Înălțimea vine din lățimea ferestrei, fără marginile de 48 ale paginii.
    let width = f32::from(window.viewport_size().width) - 96.;
    let tile_width = (width - GAP * (COLUMNS - 1) as f32) / COLUMNS as f32;
    // Pozele sunt 16:9; caseta are aceeași formă, ca `Cover` să nu iasă din colțuri.
    let height = tile_width * 9. / 16.;

    let mut grid = div().flex().flex_col().gap(px(GAP));
    let mut row = div().flex().gap(px(GAP));
    for (index, photo) in list.iter().enumerate() {
        let delay = (index as u64 * 40).min(500);
        let cell = div()
            .flex_1()
            .min_w(px(0.))
            .child(tile(index, photo, height, cx));
        row = row.child(fade_up_after(
            ("photo-tile", key * 1000 + index),
            delay,
            cell,
        ));
        if (index + 1) % COLUMNS == 0 {
            grid = grid.child(row);
            row = div().flex().gap(px(GAP));
        }
    }
    grid.child(row)
}

fn tile(index: usize, photo: &Photo, height: f32, cx: &mut Context<Swell>) -> Stateful<Div> {
    let open = cx.listener(move |swell, _: &ClickEvent, window, cx| {
        swell.photos.open = Some(index);
        swell.photos.from = 0.;
        window.focus(&swell.photos.focus);
        cx.notify();
    });
    // Pozele care așteaptă la coadă sunt estompate, ca în prototip.
    let opacity = match photo.queued {
        true => 0.45,
        false => 1.,
    };
    // Conturul alb apare doar la hover; GPUI nu poate mări caseta ca în prototip.
    let ring = div()
        .absolute()
        .size_full()
        .rounded(px(RADIUS))
        .border_2()
        .border_color(rgba(0xFFFFFF00))
        .group_hover("photo-tile", |s| s.border_color(rgba(0xFFFFFFCC)));

    let mut el = div()
        .id(("photo", index))
        .group("photo-tile")
        .relative()
        .w_full()
        .h(px(height))
        .overflow_hidden()
        .rounded(px(RADIUS))
        .bg(rgb(SURFACE))
        .opacity(opacity)
        .cursor_pointer()
        .on_press(open)
        .child(
            img(art_path(photo.art))
                .absolute()
                .size_full()
                .rounded(px(RADIUS))
                .object_fit(ObjectFit::Cover),
        );
    if let Some(percent) = photo.loading {
        el = el.child(loading_bar(percent));
    }
    el.child(ring)
}

/// Linia subțire de jos, cât s-a descărcat din poză.
fn loading_bar(percent: f32) -> Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h(px(3.))
        .bg(rgba(0xFFFFFF33))
        .child(div().h_full().w(relative(percent / 100.)).bg(rgb(ACCENT)))
}
