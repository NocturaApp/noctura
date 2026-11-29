//! Capetele unui rând din „Sursele tale”: în stânga pătratul cu inițiala, în
//! dreapta comutatorul sau, pentru o sursă stricată, butonul „Vezi eroarea”, iar
//! la sursele adăugate de om și „Elimină”.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px, rgb,
};

use crate::controls::switch;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::prefs::Source;
use crate::settings_parts::outline_button;

/// Pătratul colorat cu prima literă sau cifră din nume, așa cum se vede scris.
pub fn initial(source: &Source) -> Div {
    let mut letter = String::new();
    for c in tr(source.name).chars() {
        if c.is_alphanumeric() {
            letter = c.to_uppercase().to_string();
            break;
        }
    }
    div()
        .size(px(44.))
        .flex_none()
        .rounded(px(10.))
        .bg(rgb(source.color))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(18.))
        .font_weight(FontWeight::BOLD)
        .child(letter)
}

/// „Elimină”, doar pentru sursele adăugate de om (cele cu link).
pub fn remove_button(index: usize, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let remove =
        cx.listener(move |noctura, _: &ClickEvent, _, cx| noctura.remove_source(index, cx));
    // Id-ul cu indexul e pe ramă, ca fiecare rând să aibă butonul lui.
    div()
        .id(("settings-source-remove", index))
        .flex_none()
        .on_press(remove)
        .child(outline_button(
            "settings-source-remove-button",
            "Elimină",
            40.,
        ))
}

/// Comutatorul pentru o sursă bună, butonul „Vezi eroarea” pentru una stricată.
pub fn control(
    index: usize,
    source: &Source,
    error_open: bool,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    if source.broken.is_some() {
        let label = match error_open {
            true => "Ascunde eroarea",
            false => "Vezi eroarea",
        };
        let flip = cx.listener(|noctura, _: &ClickEvent, _, cx| {
            noctura.settings.error_open = !noctura.settings.error_open;
            cx.notify();
        });
        return outline_button("settings-source-error-button", label, 40.).on_press(flip);
    }
    let flip = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
        let source = &mut noctura.prefs.sources[index];
        source.enabled = !source.enabled;
        noctura.sources_switched(cx);
        cx.notify();
    });
    div()
        .id(("settings-source-switch", index))
        .cursor_pointer()
        .on_press(flip)
        .child(switch(source.enabled))
}
