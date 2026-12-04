//! Alegerea fontului în modul Pro: butonul arată fontul de acum; un click
//! deschide un câmp de căutare și lista fonturilor instalate, fiecare scrisă cu
//! fontul ei, ca omul să vadă ce alege. Lista se citește o singură dată, la
//! prima deschidere, pentru că sunt sute de nume.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::settings::ProPanel;
use crate::settings_parts::RING;
use crate::text_input::text_field;
use crate::theme::{ACCENT, SURFACE, TEXT, TEXT_MUTED};

pub const FONT_FIELD: &str = "subs-pro-font-filter";

/// Câte nume arătăm deodată; restul se găsesc scriind în câmp.
const SHOWN: usize = 80;

pub fn font_button(noctura: &Noctura, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let font = &noctura.prefs.subs_pro.font;
    let open = noctura.settings.sub_panel == Some(ProPanel::Font);
    let name = match font.is_empty() {
        true => tr("Obișnuit").to_string(),
        false => font.clone(),
    };
    let press = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        noctura.open_fonts(cx);
        cx.notify();
    });
    let ring = match open {
        true => ACCENT,
        false => RING,
    };
    div()
        .id("subs-pro-font")
        .min_w(px(220.))
        .px(px(14.))
        .py(px(7.))
        .rounded(px(8.))
        .border_2()
        .border_color(rgb(ring))
        .bg(rgb(SURFACE))
        .text_size(px(14.))
        .text_color(rgb(TEXT))
        .cursor_pointer()
        .on_press(press)
        .child(name)
}

pub fn font_panel(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let filter = noctura.settings.font_filter.text.to_lowercase();
    let mut list = div()
        .id("subs-pro-font-list")
        .flex()
        .flex_col()
        .max_h(px(260.))
        .overflow_y_scroll()
        .rounded(px(8.))
        .border_1()
        .border_color(rgb(RING));
    // Primul rând întoarce fontul obișnuit al mpv.
    list = list.child(font_item(0, String::new(), cx));
    let mut shown = 0;
    for (index, name) in noctura.settings.fonts.iter().enumerate() {
        if shown == SHOWN {
            break;
        }
        if name.to_lowercase().contains(&filter) {
            list = list.child(font_item(index + 1, name.clone(), cx));
            shown += 1;
        }
    }
    let field = text_field(
        FONT_FIELD,
        &noctura.settings.font_filter,
        "Caută un font",
        |s| &mut s.settings.font_filter,
        window,
        cx,
    );
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .pl(px(180.))
        .max_w(px(600.))
        .child(field)
        .child(list)
}

fn font_item(index: usize, name: String, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let chosen = name.clone();
    let press = cx.listener(move |noctura, _: &ClickEvent, _, cx| {
        noctura.prefs.subs_pro.font = chosen.clone();
        noctura.settings.sub_panel = None;
        noctura.restyle_subtitles();
        cx.notify();
    });
    let mut item = div()
        .id(("subs-pro-font-item", index))
        .px(px(12.))
        .py(px(6.))
        .text_size(px(15.))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(SURFACE)))
        .on_press(press);
    match name.is_empty() {
        true => item = item.text_color(rgb(TEXT_MUTED)).child(tr("Obișnuit")),
        false => {
            item = item
                .text_color(rgb(TEXT))
                .font_family(name.clone())
                .child(name)
        }
    }
    item
}

impl Noctura {
    fn open_fonts(&mut self, cx: &mut Context<Noctura>) {
        if self.settings.sub_panel == Some(ProPanel::Font) {
            self.settings.sub_panel = None;
            return;
        }
        self.settings.sub_panel = Some(ProPanel::Font);
        if self.settings.fonts.is_empty() {
            let mut fonts = cx.text_system().all_font_names();
            // Numele care încep cu „.” sunt fonturile ascunse ale sistemului.
            fonts.retain(|name| !name.starts_with('.'));
            fonts.sort();
            fonts.dedup();
            self.settings.fonts = fonts;
        }
    }
}
