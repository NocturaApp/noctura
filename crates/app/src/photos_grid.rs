//! Grila pozelor dintr-un album: rânduri de câte cinci casete, care apar una
//! după alta, fiecare cu miniatura ei de pe archive.org. Cât miniatura nu e pe
//! disc, caseta e estompată. Click pe o casetă deschide poza mare în vizualizator.

use gpui::{
    ClickEvent, Context, Div, Img, InteractiveElement, ObjectFit, ParentElement, Stateful, Styled,
    StyledImage, Window, div, px, rgb, rgba,
};

use crate::anim::fade_up_after;
use crate::archive::file_url;
use crate::focus_press::OnPress;
use crate::noctura::Noctura;
use crate::photos_albums::Album;
use crate::theme::SURFACE;
use crate::thumbs::web_image;

const COLUMNS: usize = 5;
const GAP: f32 = 8.;
const RADIUS: f32 = 6.;

/// `key` deosebește albumele și vizitele între ele, ca animația să pornească din nou.
pub fn photo_grid(key: usize, album: &Album, window: &Window, cx: &mut Context<Noctura>) -> Div {
    // `grid()` din GPUI nu desenează nimic, așa că așezăm rânduri de câte cinci.
    // Înălțimea vine din lățimea ferestrei, fără marginile de 48 ale paginii.
    let width = f32::from(window.viewport_size().width) - 96.;
    let tile_width = (width - GAP * (COLUMNS - 1) as f32) / COLUMNS as f32;
    // Caseta e 16:9, ca în prototip; `Cover` taie din poză cât nu încape.
    let height = tile_width * 9. / 16.;
    let mut list = Vec::new();
    if let Some(meta) = &album.meta {
        for photo in &meta.photos {
            let thumb = photo.thumb.as_ref().map(|thumb| file_url(&album.id, thumb));
            list.push(thumb.and_then(|url| web_image(&url)));
        }
    }

    let count = list.len();
    let mut grid = div().flex().flex_col().gap(px(GAP));
    let mut row = div().flex().gap(px(GAP));
    for (index, thumb) in list.into_iter().enumerate() {
        let delay = (index as u64 * 40).min(500);
        let cell = div()
            .flex_1()
            .min_w(px(0.))
            .child(tile(index, thumb, height, cx));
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
    // Ultimul rând, dacă e incomplet, primește casete goale, ca pozele să nu se lățească.
    if count % COLUMNS != 0 {
        for _ in count % COLUMNS..COLUMNS {
            row = row.child(div().flex_1().min_w(px(0.)));
        }
    }
    grid.child(row)
}

fn tile(index: usize, thumb: Option<Img>, height: f32, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let open = cx.listener(move |noctura, _: &ClickEvent, window, cx| {
        noctura.open_photo(index, window, cx);
    });
    // Miniaturile care încă se descarcă sunt estompate, ca în prototip.
    let opacity = match thumb.is_some() {
        true => 1.,
        false => 0.45,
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
        .on_press(open);
    if let Some(thumb) = thumb {
        el = el.child(
            thumb
                .absolute()
                .size_full()
                .rounded(px(RADIUS))
                .object_fit(ObjectFit::Cover),
        );
    }
    el.child(ring)
}
