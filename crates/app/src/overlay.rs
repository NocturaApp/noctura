//! Straturi desenate peste toată fereastra: fundalul care închide un meniu sau
//! o fereastră de detalii la click în afara lor. Le folosesc meniurile derulante
//! din bara de sus și fereastra de detalii a unui titlu.

use gpui::{
    AnchoredPositionMode, Deferred, Div, InteractiveElement, ParentElement, Styled, Window,
    anchored, deferred, div, point, px, rgba,
};

/// Pune `content` peste toată fereastra, din colțul stânga-sus. `deferred` îl
/// desenează după restul paginii, deci deasupra ei și fără să fie tăiat de
/// marginile bannerului sau derulat odată cu pagina. Prioritatea mai mare iese deasupra.
pub fn window_layer(priority: usize, content: Div) -> Deferred {
    let layer = anchored()
        .position_mode(AnchoredPositionMode::Window)
        .position(point(px(0.), px(0.)))
        .child(content);
    deferred(layer).with_priority(priority)
}

/// Un fundal cât fereastra, cu nuanța `tint` (0x00000000 = invizibil). `occlude`
/// oprește click-urile și hover-ul să ajungă la ce e dedesubt. Tot el oprește
/// și focusul de la tastatură să ajungă dedesubt (vezi `focus_nav::cover`).
pub fn backdrop(window: &Window, tint: u32) -> Div {
    let size = window.viewport_size();
    div()
        .w(size.width)
        .h(size.height)
        .bg(rgba(tint))
        .occlude()
        .child(crate::focus_nav::cover())
}
