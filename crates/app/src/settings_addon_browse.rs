//! „Descoperă add-on-uri”, pe fila „Surse și add-on-uri” și în configurare: lista
//! oficială a Stremio și, pe tabul „Comunitate”, cea de pe stremio-addons.net, cu cele mai populare
//! întâi. Căutarea filtrează după nume și descriere; „Arată încă” mai aduce o pagină.

use gpui::{ClickEvent, Context, Div, ParentElement, Styled, Window, div, px, rgb};

use crate::addon_browse::PAGE;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::settings_addon_card::addon_card;
use crate::settings_addon_tabs::addon_tabs;
use crate::settings_parts::{AMBER, NOTE, heading, outline_button};
use crate::text_input::text_field;
use crate::theme::{BG, SURFACE, TEXT_MUTED};

/// Secțiunea din Setări: titlul, cele două taburi și lista.
pub fn addon_browser(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    div()
        .p(px(24.))
        .flex()
        .flex_col()
        .gap(px(14.))
        .rounded(px(14.))
        .bg(rgb(SURFACE))
        .child(heading("Descoperă add-on-uri"))
        .child(addon_tabs(noctura, cx))
        .child(addon_list(noctura, window, cx))
}

/// Ce stă sub taburi: nota despre lista deschisă, căutarea și cardurile.
/// Configurarea o folosește direct, cu taburile ei deasupra.
pub fn addon_list(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let browse = &noctura.settings.browse;
    let search = text_field(
        "addon-browse-search",
        &browse.query,
        tr("Caută un add-on"),
        |s| &mut s.settings.browse.query,
        window,
        cx,
    );
    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(
            div()
                .text_size(px(14.))
                .text_color(rgb(TEXT_MUTED))
                .child(tr(about(browse.community))),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(AMBER))
                .child(tr(WARNING)),
        )
        .child(search.h(px(40.)).bg(rgb(BG)))
        .child(cards(noctura, cx))
}

/// Add-on-urile sunt făcute pentru Stremio; Noctura le citește la fel, dar nu
/// are tot ce are Stremio, deci spunem dinainte că unele pot să nu meargă.
const WARNING: &str = "Unele add-on-uri e posibil să nu meargă în Noctura. Le arătăm doar pe cele cu filme sau seriale; dacă unul nu aduce nimic, îl poți scoate din „Sursele tale”.";

/// Ce e lista deschisă. Cele din comunitate nu le verifică nimeni, deci o spunem.
fn about(community: bool) -> &'static str {
    match community {
        true => {
            "Add-on-urile comunității, cele mai populare întâi. Le face oricine și Noctura nu le verifică: instalează doar ce cunoști."
        }
        false => "Add-on-urile oficiale Stremio. Cinemeta și OpenSubtitles vin deja cu Noctura.",
    }
}

/// Cardurile, câte două pe rând, sau un mesaj cât listele vin ori dacă n-au venit.
fn cards(noctura: &Noctura, cx: &mut Context<Noctura>) -> Div {
    let browse = &noctura.settings.browse;
    let message = match (browse.loading, browse.lists.failed && browse.asked) {
        (true, _) => Some("Se încarcă listele de add-on-uri…"),
        (false, true) => Some(
            "Listele de add-on-uri n-au venit. Verifică conexiunea și deschide din nou Setările.",
        ),
        (false, false) => None,
    };
    if let Some(text) = message {
        return div()
            .text_size(px(14.))
            .text_color(rgb(NOTE))
            .child(tr(text));
    }
    let visible = browse.visible();
    if visible.is_empty() {
        return div()
            .text_size(px(14.))
            .text_color(rgb(NOTE))
            .child(tr("Niciun add-on nu se potrivește căutării."));
    }
    let mut grid = div().flex().flex_col().gap(px(12.));
    let mut line = div().flex().gap(px(12.));
    for (index, listed) in visible.iter().take(browse.shown).enumerate() {
        line = line.child(addon_card(index, listed, noctura, cx));
        if index % 2 == 1 {
            grid = grid.child(line);
            line = div().flex().gap(px(12.));
        }
    }
    // Un card rămas singur pe rând primește un loc gol lângă el, ca să nu se lățească.
    if visible.len().min(browse.shown) % 2 == 1 {
        grid = grid.child(line.child(div().flex_1()));
    }
    if visible.len() <= browse.shown {
        return grid;
    }
    let more = outline_button("addon-browse-more", "Arată încă", 40.).on_press(cx.listener(
        |noctura, _: &ClickEvent, _, cx| {
            noctura.settings.browse.shown += PAGE;
            cx.notify();
        },
    ));
    grid.child(div().flex().justify_center().child(more))
}
