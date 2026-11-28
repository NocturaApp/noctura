//! Variantele de redare de la add-on-uri, câte un rând: ce scrie add-on-ul
//! (calitatea, mărimea) și numele lui. Click pe rând pornește varianta și o ține
//! minte pentru titlu (cu „Aleasă de tine” sub ea). Cele care se deschid doar în
//! afara aplicației (YouTube, site-uri) se arată, dar estompat.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Stateful, Styled, div, px, rgb,
};

use crate::catalog::Origin;
use crate::details::DetailsState;
use crate::details_versions::BOX;
use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::pick_group::key;
use crate::swell::Swell;
use crate::theme::{TEXT, TEXT_MUTED};
use crate::versions::Version;

pub fn streams(state: &DetailsState, cx: &mut Context<Swell>) -> Div {
    let versions = &state.versions;
    let mut list = div().flex().flex_col().gap(px(8.));
    for (index, version) in versions.list.iter().enumerate() {
        let chosen = versions.chosen.as_deref() == Some(key(&version.play).as_str());
        list = list.child(row(index, version, chosen, cx));
    }
    let note = match (versions.loading, versions.list.is_empty()) {
        (true, _) => Some(tr("Se caută variante în add-on-uri…")),
        (false, false) => None,
        // Un titlu archive.org are oricum varianta de acolo, deci lipsa altora nu e o veste.
        (false, true) => match &state.details.item.origin {
            Origin::Archive => None,
            Origin::Addon { .. } if !state.details.loaded => Some(tr("Se citesc detaliile…")),
            Origin::Addon { .. } => Some(tr(
                "Niciun add-on instalat nu are o variantă de redare pentru acest titlu.",
            )),
        },
    };
    if let Some(note) = note {
        list = list.child(
            div()
                .text_size(px(14.))
                .text_color(rgb(TEXT_MUTED))
                .child(note),
        );
    }
    list
}

/// `chosen`: varianta aleasă de om, pe care o pornește și „Redă”.
fn row(index: usize, version: &Version, chosen: bool, cx: &mut Context<Swell>) -> Stateful<Div> {
    let (name, color) = match (chosen, version.playable()) {
        (true, _) => ("check", TEXT),
        (false, true) => ("play", TEXT),
        (false, false) => ("info", TEXT_MUTED),
    };
    let mut source = version.addon.clone();
    if chosen {
        source = format!("{source} · {}", tr("Aleasă de tine"));
    }
    let text = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(2.))
        .text_color(rgb(color))
        .child(version.label.clone())
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(0x8A93AA))
                .child(source),
        );
    let mut el = div()
        .id(("details-version", index))
        .px(px(18.))
        .py(px(12.))
        .flex()
        .items_center()
        .gap(px(12.))
        .rounded(px(10.))
        .bg(rgb(BOX))
        .child(icon(name, 20., color))
        .child(text);
    if version.playable() {
        el = el
            .cursor_pointer()
            .on_press(cx.listener(move |swell, _: &ClickEvent, window, cx| {
                swell.play_version(index, window, cx)
            }));
    }
    el
}
