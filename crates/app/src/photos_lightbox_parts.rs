//! Piesele mărunte ale vizualizatorului de poze: bara de sus, cu numele pozei
//! și butonul de închidere, și butoanele rotunde cu iconiță.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled,
    Window, div, px, rgb,
};

use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::swell::Swell;
use crate::theme::TEXT;

/// Numele pozei, data și aparatul, iar în dreapta X-ul care închide.
/// Ca meniul de sus, lasă loc în stânga pentru butoanele ferestrei de pe macOS.
pub fn top_bar(name: &str, caption: &'static str, window: &Window, cx: &mut Context<Swell>) -> Div {
    let left = match window.is_fullscreen() {
        true => 32.,
        false => 96.,
    };
    let close = cx.listener(|swell, _: &ClickEvent, _, cx| {
        swell.photos.open = None;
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
                .child(tr(caption)),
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
