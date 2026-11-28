//! Animațiile scurte ale interfeței: un ecran, un meniu sau o fereastră apar
//! estompat și alunecă puțin în poziție, în loc să sară brusc pe ecran.
//! GPUI pornește animația prima dată când vede un `id`; un `id` nou o reia.

use std::time::Duration;

use gpui::{
    Animation, AnimationElement, AnimationExt, Div, ElementId, Styled, ease_in_out, ease_out_quint,
    px,
};

/// Apare din transparent și urcă `rise` pixeli până la locul lui.
pub fn fade_up(id: impl Into<ElementId>, rise: f32, el: Div) -> AnimationElement<Div> {
    let animation = Animation::new(Duration::from_millis(320)).with_easing(ease_out_quint());
    el.relative().with_animation(id, animation, move |el, t| {
        el.opacity(t).top(px(rise * (1. - t)))
    })
}

/// La fel, dar pornește după `delay` milisecunde; pentru rânduri care apar pe rând.
pub fn fade_up_after(id: impl Into<ElementId>, delay: u64, el: Div) -> AnimationElement<Div> {
    let total = delay + 420;
    let start = delay as f32 / total as f32;
    // Până la `start` elementul stă invizibil, apoi animația rulează normal.
    let easing = move |t: f32| {
        let late = ((t - start) / (1. - start)).clamp(0., 1.);
        ease_out_quint()(late)
    };
    let animation = Animation::new(Duration::from_millis(total)).with_easing(easing);
    el.relative()
        .with_animation(id, animation, |el, t| el.opacity(t).top(px(24. * (1. - t))))
}

/// Apare din lateral: `from` pozitiv vine din dreapta, negativ din stânga.
pub fn slide_in(id: impl Into<ElementId>, from: f32, el: Div) -> AnimationElement<Div> {
    let animation = Animation::new(Duration::from_millis(360)).with_easing(ease_out_quint());
    el.relative().with_animation(id, animation, move |el, t| {
        el.opacity(t).left(px(from * (1. - t)))
    })
}

/// Doar estompare, pentru fundaluri și imagini mari.
pub fn fade(id: impl Into<ElementId>, millis: u64, el: Div) -> AnimationElement<Div> {
    let animation = Animation::new(Duration::from_millis(millis)).with_easing(ease_in_out);
    el.with_animation(id, animation, |el, t| el.opacity(t))
}

/// Pulsează la nesfârșit între transparent și opac: cursorul din câmpurile de text.
pub fn blink(id: impl Into<ElementId>, el: Div) -> AnimationElement<Div> {
    let animation = Animation::new(Duration::from_millis(1000)).repeat();
    el.with_animation(id, animation, |el, t| {
        // Vizibil în prima jumătate a secundei, ascuns în a doua, ca pe macOS.
        let on = match t < 0.5 {
            true => 1.,
            false => 0.,
        };
        el.opacity(on)
    })
}
