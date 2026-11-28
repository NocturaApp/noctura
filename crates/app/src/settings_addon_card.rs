//! Un card din „Descoperă add-on-uri”: inițiala colorată, numele, ce aduce
//! add-on-ul (cataloage, stream-uri, subtitrări), descrierea și butonul. Un
//! add-on care cere configurare nu se poate instala din listă: butonul deschide
//! pagina lui, de unde omul își ia linkul și îl lipește mai sus.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, SharedString,
    Stateful, Styled, div, px, rgb,
};
use noctura_addons::Listed;

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::settings_parts::{AMBER, NOTE, outline_button};
use crate::settings_source_add::COLORS;
use crate::theme::{BG, TEXT_MUTED};

/// Cardul are id-ul lui, ca butoanele din carduri diferite să nu se încurce.
pub fn addon_card(
    index: usize,
    listed: &Listed,
    noctura: &Noctura,
    cx: &mut Context<Noctura>,
) -> Stateful<Div> {
    let manifest = &listed.manifest;
    let title = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::BOLD)
                .truncate()
                .child(manifest.name.clone()),
        )
        .child(
            div()
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(NOTE))
                .child(kinds(listed)),
        );
    let top = div()
        .flex()
        .items_center()
        .gap(px(12.))
        .child(initial(index, &manifest.name))
        .child(title)
        .child(button(listed, noctura, cx));
    let card = div()
        .id(("addon-card", index))
        .flex_1()
        .min_w(px(0.))
        .p(px(16.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .rounded(px(12.))
        .bg(rgb(BG))
        .child(top)
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(TEXT_MUTED))
                .line_clamp(2)
                .text_ellipsis()
                .child(manifest.description.clone()),
        );
    match &noctura.settings.browse.failed {
        Some((link, error)) if *link == listed.link => card.child(
            div()
                .text_size(px(13.))
                .text_color(rgb(AMBER))
                .child(error.clone()),
        ),
        _ => card,
    }
}

/// „Catalog · Stream-uri”: ce aduce add-on-ul, în cuvintele aplicației.
fn kinds(listed: &Listed) -> SharedString {
    let mut words = Vec::new();
    for (resource, word) in [
        ("catalog", "Cataloage"),
        ("stream", "Stream-uri"),
        ("subtitles", "Subtitrări"),
    ] {
        if listed.manifest.has(resource) {
            words.push(tr(word).to_string());
        }
    }
    words.join(" · ").into()
}

fn initial(index: usize, name: &str) -> Div {
    let letter = name.chars().find(|c| c.is_alphanumeric()).unwrap_or('?');
    div()
        .size(px(40.))
        .flex_none()
        .rounded(px(10.))
        .bg(rgb(COLORS[index % COLORS.len()]))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(17.))
        .font_weight(FontWeight::BOLD)
        .child(letter.to_uppercase().to_string())
}

/// „Instalat”, „Se instalează…”, „Configurează” sau „Instalează”.
fn button(listed: &Listed, noctura: &Noctura, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let installed = noctura.prefs.sources.iter().any(|s| s.link == listed.link);
    let installing = noctura.settings.browse.installing.as_deref() == Some(listed.link.as_str());
    if installed {
        return quiet("Instalat");
    }
    if installing {
        return quiet("Se instalează…");
    }
    if listed.manifest.behavior_hints.configuration_required {
        let page = listed.configure_page();
        return outline_button("addon-browse-configure", "Configurează", 36.)
            .on_press(cx.listener(move |_, _: &ClickEvent, _, cx| cx.open_url(&page)));
    }
    let link = listed.link.clone();
    outline_button("addon-browse-add", "Instalează", 36.).on_press(
        cx.listener(move |noctura, _: &ClickEvent, _, cx| noctura.install_listed(link.clone(), cx)),
    )
}

/// Starea fără acțiune: același loc ca butonul, fără contur.
fn quiet(label: &'static str) -> Stateful<Div> {
    div()
        .id("addon-browse-state")
        .flex_none()
        .h(px(36.))
        .px(px(12.))
        .flex()
        .items_center()
        .text_size(px(14.))
        .text_color(rgb(NOTE))
        .child(tr(label))
}
