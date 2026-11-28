//! Poza din vizualizator: cea mare, de pe disc, dacă s-a descărcat; altfel
//! miniatura ei, mărită, cu un rând care spune că poza mare vine sau că n-a mers.
//! Poza încape întreagă în ramă (`Contain`): pozele vechi nu sunt 16:9.

use gpui::{
    Div, Img, InteractiveElement, ObjectFit, ParentElement, Styled, StyledImage, div, img, px, rgba,
};

use crate::archive::file_url;
use crate::lang::tr;
use crate::photo_full::{full_file, full_key, full_size};
use crate::photos::PhotosState;
use crate::photos_albums::Album;
use crate::photos_meta::PhotoFile;
use crate::thumbs::web_image;

pub fn picture(
    state: &PhotosState,
    album: &Album,
    photo: &PhotoFile,
    width: f32,
    height: f32,
) -> Div {
    let key = full_key(&album.id, &photo.name);
    // `occlude`: click-ul pe poză nu ajunge la fundal, care ar închide vizualizatorul.
    let mut frame = div()
        .relative()
        .w(px(width))
        .h(px(height))
        .overflow_hidden()
        .rounded(px(8.))
        .occlude();
    // Miniatura stă mereu dedesubt: o poză mare se decodează câteva clipe, iar
    // până atunci GPUI nu desenează nimic în locul ei.
    let thumb = photo.thumb.as_ref().map(|thumb| file_url(&album.id, thumb));
    if let Some(small) = thumb.and_then(|url| web_image(&url)) {
        frame = frame.child(layer(small.object_fit(ObjectFit::Contain)));
    }
    if full_size(&key).is_some() {
        let big = img(full_file(&key)).object_fit(ObjectFit::Contain);
        return frame.child(layer(big));
    }
    let text = match state.broken.contains(&key) {
        true => tr("Poza nu s-a putut descărca."),
        false => tr("Se descarcă poza…"),
    };
    frame.child(notice(text))
}

/// O poză care umple rama; miniatura și poza mare stau una peste alta.
fn layer(picture: Img) -> Div {
    div().absolute().size_full().child(picture.size_full())
}

/// Eticheta mică din colțul de jos, peste miniatură.
fn notice(text: &'static str) -> Div {
    div()
        .absolute()
        .bottom(px(12.))
        .left(px(12.))
        .px(px(10.))
        .py(px(4.))
        .rounded(px(6.))
        .bg(rgba(0x000000B3))
        .text_size(px(13.))
        .child(text)
}
