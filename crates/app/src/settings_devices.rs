//! Dispozitivele legate de serverul de acasă, pe fila „Server acasă”, cât
//! serverul rulează: butonul care dă un cod pentru unul nou (valabil
//! `CODE_LIFE`, apoi dispare) și lista, cu „Scoate” la fiecare.

use std::time::Duration;

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div,
    px,
};
use noctura_server::{CODE_LIFE, Device};

use crate::controls::section_box;
use crate::focus_press::OnPress;
use crate::noctura::Noctura;
use crate::settings_parts::{heading, outline_button};
use crate::settings_server::note;

pub fn devices_section(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let server = &noctura.home_server;
    let ask = outline_button("settings-device-code", "Cod pentru un dispozitiv nou", 40.).on_press(
        cx.listener(|noctura, _: &ClickEvent, _, cx| {
            noctura.new_device_code();
            noctura.home_server.read_devices();
            cx.notify();
        }),
    );
    let mut section = div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(heading("Dispozitive"))
        .child(note(
            "Pe celălalt dispozitiv, în Setări → Server acasă, scrie adresa serverului și codul de aici. Toate profilurile vor fi acolo.",
        ))
        .child(div().flex().child(ask));
    let life = Duration::from_secs(CODE_LIFE as u64);
    if let Some((code, made)) = &server.code
        && made.elapsed() < life
    {
        section = section.child(code_box(code));
    }
    if server.devices.is_empty() {
        section = section.child(note("Niciun dispozitiv legat încă."));
    }
    for (index, device) in server.devices.iter().enumerate() {
        section = section.child(device_row(index, device, cx));
    }
    section
}

fn code_box(code: &str) -> Div {
    let big = div()
        .text_size(px(32.))
        .font_weight(FontWeight::BOLD)
        .child(code.to_string());
    section_box().gap(px(4.)).child(big).child(note(
        "Codul e bun 10 minute și se folosește o singură dată.",
    ))
}

fn device_row(index: usize, device: &Device, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let id = device.id;
    let remove = outline_button("settings-device-remove", "Scoate", 36.).on_press(cx.listener(
        move |noctura, _: &ClickEvent, _, cx| {
            noctura.remove_device(id);
            cx.notify();
        },
    ));
    let name = div()
        .flex_1()
        .text_size(px(16.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(device.name.clone());
    section_box()
        .id(("settings-device", index))
        .flex_row()
        .items_center()
        .gap(px(10.))
        .child(name)
        .child(remove)
}
