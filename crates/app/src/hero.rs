//! Imaginea mare de sus de pe Acasă: titlul recomandat, cu „Redă” și „Mai multe”.
//! Două gradiente întunecă stânga și josul imaginii, ca textul să se citească
//! pe orice poză și rândurile de dedesubt să intre lin peste ea.

use gpui::{
    Context, Div, IntoElement, ObjectFit, ParentElement, Styled, StyledImage, div,
    linear_color_stop, linear_gradient, px, rgb, rgba,
};

use crate::anim::{fade, fade_up};
use crate::catalog::Featured;
use crate::hero_details::details;
use crate::home::TOP_BAR;
use crate::layout;
use crate::noctura::Noctura;
use crate::theme::{BG, BG_CLEAR};
use crate::thumbs::art_image;

/// Cât de mult se întunecă toată poza (ultimii doi digiți: opacitatea).
const DIM: u32 = 0x0B0F1A38;

/// `visit` vine de la `Noctura`: la fiecare intrare pe Acasă imaginea și textul apar din nou animat.
pub fn hero(f: &Featured, visit: usize, cx: &mut Context<Noctura>) -> impl IntoElement {
    // Fundalurile de la Cinemeta au uneori numele filmului scris pe ele; umbra
    // din stânga trebuie să-l acopere sub titlul nostru, nu să-l lase să se vadă prin el.
    let left_shade = linear_gradient(
        90.,
        linear_color_stop(rgba(0x0B0F1AFA), 0.),
        linear_color_stop(rgba(BG_CLEAR), 0.78),
    );
    let bottom_fade = linear_gradient(
        0.,
        linear_color_stop(rgb(BG), 0.),
        linear_color_stop(rgba(BG_CLEAR), 1.),
    );

    // `Cover` mărește poza peste marginea bannerului; `overflow_hidden` o taie.
    div()
        .relative()
        .w_full()
        .h(px(layout::pick(760., 420.)))
        .overflow_hidden()
        .child(fade(("hero-art", visit), 700, picture(f)))
        // Toată poza puțin mai întunecată, ca la Netflix: textul și butoanele ies în față.
        .child(div().absolute().size_full().bg(rgba(DIM)))
        .child(div().absolute().size_full().bg(left_shade))
        .child(
            div()
                .absolute()
                .bottom_0()
                .w_full()
                .h(px(260.))
                .bg(bottom_fade),
        )
        .child(
            div()
                .absolute()
                // Cu marginea dreaptă textul are o lățime și se rupe pe rânduri
                // în fereastra îngustă, în loc să iasă din ecran.
                .left(px(layout::side()))
                .right(px(layout::side()))
                // La mijloc între meniu și primul rând, care urcă peste imagine:
                // ancorat de jos, textul lăsa mult gol sub meniu și se lipea de
                // rând. Un titlu pe două rânduri crește la fel în sus și în jos.
                .top(px(TOP_BAR))
                .bottom(px(rows_overlap()))
                .flex()
                .items_center()
                .child(div().max_w(px(600.)).child(fade_up(
                    ("hero-text", visit),
                    28.,
                    details(f, cx),
                ))),
        )
}

/// Cât urcă rândurile de pe Acasă peste imagine (`home.rs`).
pub fn rows_overlap() -> f32 {
    layout::pick(150., 40.)
}

/// Imaginea titlului; cât o miniatură încă se descarcă, rămâne fundalul.
fn picture(f: &Featured) -> Div {
    let el = div().absolute().size_full();
    match art_image(&f.picture) {
        Some(picture) => el.child(picture.size_full().object_fit(ObjectFit::Cover)),
        None => el,
    }
}
