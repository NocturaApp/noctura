//! Sub câmpul „Adaugă o sursă”: ce s-a aflat despre add-on-ul lipit. Cât se citește
//! manifestul, o notă; la o greșeală, ce n-a mers; când e gata, numele adevărat, ce
//! știe add-on-ul și avertismentul că va vedea ce cauți și ce vezi, cu „Instalează”.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Styled, div, px, rgb,
};
use noctura_addons::Addon;

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::noctura_addons::AddonCheck;
use crate::settings_parts::{AMBER, AMBER_BG, NOTE, outline_button, warning};
use crate::theme::{BG, TEXT, TEXT_MUTED};

pub fn addon_check(noctura: &Noctura, cx: &mut Context<Noctura>) -> Option<Div> {
    match &noctura.settings.addon_check {
        AddonCheck::Idle => None,
        AddonCheck::Loading => Some(
            div()
                .text_size(px(14.))
                .text_color(rgb(NOTE))
                .child(tr("Se citește manifestul add-on-ului…")),
        ),
        AddonCheck::Failed(error) => Some(failed(error)),
        AddonCheck::Ready(addon) => Some(ready(addon, cx)),
    }
}

fn failed(error: &str) -> Div {
    div()
        .px(px(16.))
        .py(px(14.))
        .rounded(px(10.))
        .bg(rgb(AMBER_BG))
        .text_color(rgb(AMBER))
        .text_size(px(14.))
        .child(tr("Nu e un add-on pe care să-l putem folosi: {}").replace("{}", error))
}

fn ready(addon: &Addon, cx: &mut Context<Noctura>) -> Div {
    let m = &addon.manifest;
    let install = div()
        .id("settings-addon-install")
        .h(px(40.))
        .px(px(18.))
        .flex()
        .items_center()
        .rounded(px(8.))
        .bg(rgb(TEXT))
        .text_color(rgb(BG))
        .text_size(px(14.))
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .on_press(cx.listener(|noctura, _: &ClickEvent, _, cx| noctura.install_checked(cx)))
        .child(tr("Instalează"));
    let cancel = outline_button("settings-addon-cancel", "Renunță", 40.)
        .on_press(cx.listener(|noctura, _: &ClickEvent, _, cx| noctura.cancel_check(cx)));
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::BOLD)
                .child(format!("{} {}", m.name, m.version)),
        )
        .child(div().text_size(px(14.)).text_color(rgb(TEXT_MUTED)).child(m.description.clone()))
        .child(div().text_size(px(13.)).text_color(rgb(NOTE)).child(abilities(addon)))
        .child(warning(
            "Add-on-ul va afla ID-urile titlurilor pe care le cauți și le vezi (de obicei ID-ul IMDb). Cererile trec pe drumul ales în Confidențialitate, dar ce aduce add-on-ul e alegerea și răspunderea ta.",
        ))
        .child(div().flex().gap(px(10.)).child(install).child(cancel))
}

/// „Știe: cataloage, surse de redare · pentru: filme, seriale”.
fn abilities(addon: &Addon) -> String {
    let mut can = Vec::new();
    for name in addon.manifest.resource_names() {
        can.push(word(&name).to_string());
    }
    let mut kinds = Vec::new();
    for kind in &addon.manifest.types {
        kinds.push(word(kind).to_string());
    }
    tr("Știe: {can} · pentru: {kinds}")
        .replace("{can}", &can.join(", "))
        .replace("{kinds}", &kinds.join(", "))
}

/// Numele din protocol, pe înțelesul omului; ce nu știm rămâne cum e.
fn word(name: &str) -> &str {
    match name {
        "catalog" => tr("cataloage"),
        "meta" => tr("detalii"),
        "stream" => tr("surse de redare"),
        "subtitles" => tr("subtitrări"),
        "movie" => tr("filme"),
        "series" => tr("seriale"),
        "channel" => tr("canale"),
        _ => name,
    }
}
