//! Butoanele rotunde din fereastra de detalii („Lista mea” și „Păstrează pe
//! disc”), animate la apăsare. Fără animație, iconița se schimba brusc și nu
//! se simțea că apăsarea a avut efect. Acum iconița nouă apare rotindu-se și
//! mărindu-se puțin peste mărimea ei (un „pop”), iar un inel pornește din
//! buton, se lărgește și se stinge.

use std::f32::consts::PI;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, Div, InteractiveElement, ParentElement, Stateful, Styled,
    Transformation, div, px, radians, rgb, rgba, size,
};

use crate::icon::icon;

const SIZE: f32 = 48.;

/// `turn` crește la fiecare apăsare: un `id` nou pornește animația din nou.
/// La 0 (fereastra abia s-a deschis) butonul apare liniștit, fără animație.
pub fn round_toggle(
    id: &'static str,
    name: &'static str,
    color: u32,
    on: bool,
    turn: usize,
) -> Stateful<Div> {
    // Starea „pornit” se vede și pe contur și pe fundal, nu doar pe iconiță.
    let (border, fill) = match on {
        true => (rgb(color), rgba(0xFF7A5926)),
        false => (rgba(0xFFFFFFB3), rgba(0x252D4266)),
    };
    let button = div()
        .id(id)
        .relative()
        .size(px(SIZE))
        .flex_none()
        .rounded_full()
        .border_2()
        .border_color(border)
        .bg(fill)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(rgba(0x252D42CC)));
    if turn == 0 {
        return button.child(icon(name, 22., color));
    }
    button
        .child(ripple((id, turn), color))
        .child(popped_icon((name, turn), name, color))
}

/// Iconița intră rotită un sfert de cerc și mică, apoi trece puțin peste
/// mărimea ei și revine, ca un arc.
fn popped_icon(
    id: impl Into<gpui::ElementId>,
    name: &'static str,
    color: u32,
) -> impl gpui::IntoElement {
    // GPUI cere ca timpul animației să rămână între 0 și 1, deci depășirea
    // („back out”) se calculează aici, nu ca funcție de easing.
    let animation = Animation::new(Duration::from_millis(420));
    icon(name, 22., color).with_animation(id, animation, |svg, time| {
        let t = back_out(time);
        let scale = 0.4 + 0.6 * t;
        let turn = Transformation::rotate(radians(-PI / 2. * (1. - t)));
        svg.with_transformation(turn.with_scaling(size(scale, scale)))
    })
}

/// Inelul care pornește din marginea butonului, crește cu 28 px și se stinge.
fn ripple(id: impl Into<gpui::ElementId>, color: u32) -> impl gpui::IntoElement {
    let animation = Animation::new(Duration::from_millis(520)).with_easing(gpui::ease_out_quint());
    div()
        .absolute()
        .rounded_full()
        .border_2()
        .border_color(rgb(color))
        .with_animation(id, animation, |ring, t| {
            let ring_size = SIZE + 28. * t;
            // Poziția e față de interiorul butonului, adică după chenarul de 2 px.
            let offset = (SIZE - ring_size) / 2. - 2.;
            ring.size(px(ring_size))
                .top(px(offset))
                .left(px(offset))
                .opacity(0.7 * (1. - t))
        })
}

/// Curba „back out”: depășește ușor capătul și revine, ca un arc care se oprește.
fn back_out(t: f32) -> f32 {
    let overshoot = 1.70158;
    let x = t - 1.;
    1. + (overshoot + 1.) * x * x * x + overshoot * x * x
}
