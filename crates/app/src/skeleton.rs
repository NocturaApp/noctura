//! Cardurile „schelet”: cât poza unui card e pe drum, peste fundalul lui pulsează
//! încet un strat puțin mai deschis, ca omul să vadă că acolo vine ceva, nu un
//! card gol. Toate pulsează în același ritm, după un ceas comun: fiecare cu
//! ceasul lui (cum pornește animația GPUI la prima apariție) ar clipi în valuri.

use std::f32::consts::TAU;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

use gpui::{
    Animation, AnimationElement, AnimationExt, Div, ElementId, ParentElement, Styled, div, px, rgb,
};

use crate::card::RADIUS;
use crate::catalog::Art;
use crate::theme::{SKELETON, SURFACE};
use crate::thumbs::download_of;
use crate::thumbs_waiting::is_waiting;

/// O pulsație întreagă: destul de lentă ca să nu obosească ochiul.
const PERIOD: f32 = 1.6;

static START: LazyLock<Instant> = LazyLock::new(Instant::now);

/// Poza titlului e cerută și încă n-a ajuns pe disc.
pub fn waiting_for(art: &Art) -> bool {
    match download_of(art) {
        Some((key, _)) => is_waiting(&key),
        None => false,
    }
}

/// Stratul care pulsează peste tot cardul. `id` trebuie să fie unic doar în
/// cardul lui: GPUI ține starea animației sub `id`-ul cardului.
pub fn pulse(id: impl Into<ElementId>) -> AnimationElement<Div> {
    let layer = div()
        .absolute()
        .size_full()
        .rounded(px(RADIUS))
        .bg(rgb(SKELETON));
    // `repeat` doar cere cadre noi cât se vede stratul; timpul îl ia din ceasul comun.
    let animation = Animation::new(Duration::from_secs_f32(PERIOD)).repeat();
    layer.with_animation(id, animation, |el, _| el.opacity(wave()))
}

/// Un card gol, de mărimea dată, care pulsează; pentru titlurile încă necerute.
pub fn empty_card(id: impl Into<ElementId>, width: f32, height: f32) -> Div {
    div()
        .relative()
        .flex_none()
        .w(px(width))
        .h(px(height))
        .rounded(px(RADIUS))
        .bg(rgb(SURFACE))
        .child(pulse(id))
}

/// Între 0 și 1, lin, după ceasul comun.
fn wave() -> f32 {
    let phase = START.elapsed().as_secs_f32() % PERIOD / PERIOD;
    0.5 - 0.5 * (phase * TAU).cos()
}
