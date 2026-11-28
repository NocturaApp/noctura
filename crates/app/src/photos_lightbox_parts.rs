//! Piesele mărunte ale vizualizatorului de poze: bara de sus, cu numele pozei
//! și butonul de închidere, și butoanele rotunde cu iconiță.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled,
    Window, div, px, rgb,
};

use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::noctura::Noctura;
use crate::theme::TEXT;

/// Numele pozei, mărimea și data, iar în dreapta X-ul care închide.
/// Lasă loc în stânga pentru butoanele ferestrei de pe macOS; ceva mai mult
/// decât meniul de sus, unde după butoane vine întâi sigla, nu un text îngroșat.
pub fn top_bar(name: &str, caption: String, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let left = match window.is_fullscreen() {
        true => 32.,
        false => 116.,
    };
    let close = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        noctura.photos.open = None;
        cx.notify();
    });
    div()
        .flex()
        .items_center()
        .gap(px(16.))
        .pl(px(left))
        .pr(px(32.))
        .py(px(20.))
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(name.to_string()),
        )
        .child(
            div()
                .text_size(px(14.))
                .text_color(rgb(0x8A93AA))
                .child(caption),
        )
        // Distanțier, nu `ml_auto()`: marginea automată anulează `gap`-ul în GPUI.
        .child(div().flex_1())
        .child(round_button("photo-close", "x", 48., 20.).on_press(close))
}

/// Un buton rotund, închis la culoare, cu iconița albă în mijloc. `occlude`
/// oprește click-ul să ajungă la fundal, care ar închide vizualizatorul.
pub fn round_button(id: &'static str, icon_name: &str, size: f32, icon_size: f32) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .size(px(size))
        .rounded_full()
        .bg(rgb(0x1B2234))
        .hover(|s| s.bg(rgb(0x252D42)))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .occlude()
        .child(icon(icon_name, icon_size, TEXT))
}
