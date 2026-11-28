//! Fundalul configurării: câte o imagine de film pentru fiecare pas, foarte
//! întunecată, ca textul să se citească. La schimbarea pasului imaginea nouă se
//! estompează peste cea veche, iar amândouă plutesc încet, ca să pară vii.

use std::f32::consts::PI;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, Div, ObjectFit, ParentElement, Styled, StyledImage, div, img,
    linear_color_stop, linear_gradient, relative, rgb, rgba,
};

use crate::anim::fade;
use crate::catalog::art_path;
use crate::setup::SetupState;
use crate::theme::{BG, BG_CLEAR};

/// Imaginea fiecărui pas, în ordine.
const ART: [&str; 5] = ["sintel", "cosmos", "tears", "elephants", "spring"];

pub fn backdrop(state: &SetupState) -> Div {
    let left_shade = linear_gradient(
        90.,
        linear_color_stop(rgba(0x0B0F1AF7), 0.),
        linear_color_stop(rgba(0x0B0F1A80), 0.7),
    );
    let bottom_fade = linear_gradient(
        0.,
        linear_color_stop(rgb(BG), 0.),
        linear_color_stop(rgba(BG_CLEAR), 0.5),
    );
    // `Cover` desenează și în afara marginilor; `overflow_hidden` taie surplusul.
    let mut layers = div().absolute().size_full().overflow_hidden().bg(rgb(BG));
    // Imaginea veche rămâne dedesubt cu același `id` ca înainte, deci își
    // continuă plutirea fără să sară; cea nouă se estompează peste ea.
    if state.turn > 0 {
        layers = layers.child(art_layer(state.turn - 1, state.from));
    }
    layers
        .child(art_layer(state.turn, state.step))
        .child(div().absolute().size_full().bg(rgba(0x0B0F1A66)))
        .child(div().absolute().size_full().bg(left_shade))
        .child(div().absolute().size_full().bg(bottom_fade))
}

fn art_layer(turn: usize, step: usize) -> gpui::AnimationElement<Div> {
    let layer = div().absolute().size_full().child(drifting(step));
    fade(("setup-art", turn), 900, layer)
}

/// Imaginea pasului, puțin mai mare decât fereastra, care alunecă stânga-dreapta
/// în 40 de secunde. Curba cosinus o face să încetinească lin la capete.
fn drifting(step: usize) -> gpui::AnimationElement<Div> {
    let art = ART[step.min(ART.len() - 1)];
    let image = div()
        .absolute()
        .top_0()
        .h_full()
        .w(relative(1.08))
        .child(img(art_path(art)).size_full().object_fit(ObjectFit::Cover));
    let swing = |t: f32| 0.5 - 0.5 * (2. * PI * t).cos();
    let animation = Animation::new(Duration::from_secs(40))
        .repeat()
        .with_easing(swing);
    image.with_animation(("setup-drift", step), animation, |el, t| {
        el.left(relative(-0.08 * t))
    })
}
