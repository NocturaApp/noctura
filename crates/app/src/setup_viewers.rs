//! Pasul „Cine se uită?” din configurare: aici se fac profilurile, cu aceleași
//! dale și același formular ca pe ecranul de profiluri (`who_*.rs`), inclusiv
//! profilul „Copii” și poza. Vine după „Ce-ți place?”, ca gusturile alese acolo
//! să rămână ale profilului principal, cel care face configurarea.

use gpui::{Context, Div, ParentElement, Styled, Window, div, px};

use crate::noctura::Noctura;
use crate::setup_heading::step_heading;
use crate::who_form::viewer_form;
use crate::who_tile::{add_tile, viewer_tile};

/// Al câtelea pas e acesta.
pub const VIEWERS_STEP: usize = 5;

pub fn viewers_step(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let heading = step_heading(
        VIEWERS_STEP,
        "Cine se uită?",
        "Fă câte un profil pentru fiecare om din casă, cu gusturile și istoricul lui. Un profil „Copii” arată doar animație și filme de familie.",
    );
    let step = div()
        .w_full()
        .max_w(px(900.))
        .flex()
        .flex_col()
        .gap(px(22.));
    if noctura.viewers.form.open {
        return step.child(heading).child(viewer_form(noctura, window, cx));
    }
    // Un clic pe un profil îl schimbă: aici nu se intră încă în profiluri.
    let mut tiles = div().flex().flex_wrap().gap(px(24.));
    for viewer in &noctura.viewers.all.list {
        tiles = tiles.child(viewer_tile(viewer, true, cx));
    }
    step.child(heading).child(tiles.child(add_tile(cx)))
}
