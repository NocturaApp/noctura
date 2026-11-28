//! Formularul unui profil, pe „Cine se uită?”: numele, bifa „Profil pentru
//! copii” și, doar la copii, un PIN opțional care protejează ieșirea din profil.
//! La un profil existent apare și „Șterge profilul” (nu la cel principal).

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Styled, Window, div,
    px, rgb,
};

use crate::controls::switch;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::settings_parts::{field_block, outline_button};
use crate::setup_buttons::{ghost_button, primary_button};
use crate::swell::Swell;
use crate::text_input::text_field;
use crate::theme::{SURFACE, TEXT_MUTED};

pub fn viewer_form(swell: &Swell, window: &Window, cx: &mut Context<Swell>) -> Div {
    let form = &swell.viewers.form;
    let title = match form.editing {
        Some(_) => tr("Schimbă profilul"),
        None => tr("Profil nou"),
    };
    let name = text_field(
        "viewer-name",
        &form.name,
        tr("de exemplu Ana"),
        |s| &mut s.viewers.form.name,
        window,
        cx,
    );
    let mut el = div()
        .w(px(440.))
        .flex()
        .flex_col()
        .gap(px(20.))
        .child(
            div()
                .text_size(px(32.))
                .font_weight(FontWeight::BOLD)
                .child(title),
        )
        .child(field_block("Nume", name.bg(rgb(SURFACE)), None))
        .child(kids_row(form.kids, cx));
    if form.kids {
        let pin = text_field(
            "viewer-pin",
            &form.pin,
            tr("gol = fără PIN"),
            |s| &mut s.viewers.form.pin,
            window,
            cx,
        );
        let note = Some("Cine iese din profilul „Copii” trebuie să știe PIN-ul.");
        el = el.child(field_block("PIN (opțional)", pin.bg(rgb(SURFACE)), note));
    }
    el.child(buttons(swell, cx))
}

fn kids_row(on: bool, cx: &mut Context<Swell>) -> gpui::Stateful<Div> {
    let words = div()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(div().text_size(px(16.)).child(tr("Profil pentru copii")))
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(TEXT_MUTED))
                .child(tr(
                    "Doar animație și filme pentru toată familia, fără setări.",
                )),
        );
    div()
        .id("viewer-kids")
        .flex()
        .items_center()
        .gap(px(16.))
        .cursor_pointer()
        .child(words)
        .child(switch(on))
        .on_press(cx.listener(|swell, _: &ClickEvent, _, cx| {
            swell.viewers.form.kids = !swell.viewers.form.kids;
            cx.notify();
        }))
}

fn buttons(swell: &Swell, cx: &mut Context<Swell>) -> Div {
    let save = primary_button("Salvează").id("viewer-save").on_press(
        cx.listener(|swell, _: &ClickEvent, window, cx| swell.save_viewer_form(window, cx)),
    );
    let cancel = ghost_button("Renunță")
        .id("viewer-cancel")
        .on_press(cx.listener(|swell, _: &ClickEvent, _, cx| {
            swell.viewers.form.open = false;
            cx.notify();
        }));
    let row = div().flex().gap(px(12.)).child(save).child(cancel);
    // Profilul principal ține datele de dinainte de profiluri: nu se șterge.
    let removable = match swell.viewers.form.editing {
        Some(id) => swell.viewers.all.get(id).filter(|viewer| !viewer.is_main()),
        None => None,
    };
    let Some(viewer) = removable else {
        return row;
    };
    let id = viewer.id;
    let remove = outline_button("viewer-remove", "Șterge profilul", 52.).on_press(
        cx.listener(move |swell, _: &ClickEvent, window, cx| swell.remove_viewer(id, window, cx)),
    );
    row.child(div().flex_1()).child(remove)
}
