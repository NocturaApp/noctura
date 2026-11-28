//! Secțiunea „variante” din detalii: caseta „Se redă de la archive.org” pentru
//! titlurile de acolo, apoi, la seriale, alegerea episodului, apoi variantele
//! găsite de add-on-urile de stream-uri pornite (`details_streams.rs`).

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Stateful, Styled, div, px, rgb,
};

use crate::archive::SOURCE_NAME;
use crate::archive_video::size_text;
use crate::catalog::Origin;
use crate::details::DetailsState;
use crate::details_episode::episode_picker;
use crate::details_streams::streams;
use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::pick_group::key;
use crate::theme::SAFE;

pub const BOX: u32 = 0x1F2638;

pub fn versions(state: &DetailsState, cx: &mut Context<Noctura>) -> Div {
    let mut column = div().flex().flex_col().gap(px(12.));
    if let Origin::Archive = state.details.item.origin {
        column = column.child(archive_box(state, cx));
    }
    if let Some(picker) = episode_picker(state, cx) {
        column = column.child(picker);
    }
    column.child(streams(state, cx))
}

/// Sursa archive.org și fișierul care se va reda, cu mărimea lui. Un click o
/// pornește și o face din nou sursa titlului, dacă omul alesese altă variantă.
fn archive_box(state: &DetailsState, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let d = &state.details;
    let video = match &d.meta {
        Some(meta) => meta.video.as_ref(),
        None => None,
    };
    let detail = match (video, d.loaded) {
        (Some(file), _) => format!("{} · {}", file.name, size_text(file.size)),
        (None, false) => tr("Se citesc detaliile…").to_string(),
        (None, true) => tr("Se alege cel mai mare fișier video din torrent.").to_string(),
    };
    // Cu altă variantă aleasă, „Redă” n-o mai pornește pe aceasta.
    let (heading, mark) = match other_chosen(state) {
        true => ("Redă de la {}", "play"),
        false => ("Se redă de la {}", "check"),
    };
    let summary = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(tr(heading).replace("{}", SOURCE_NAME))
        .child(
            div()
                .text_size(px(13.))
                .text_color(rgb(0x8A93AA))
                .child(detail),
        );
    div()
        .id("details-archive")
        .px(px(18.))
        .py(px(16.))
        .flex()
        .items_center()
        .gap(px(12.))
        .rounded(px(10.))
        .bg(rgb(BOX))
        .cursor_pointer()
        .on_press(
            cx.listener(|noctura, _: &ClickEvent, window, cx| noctura.play_archive(window, cx)),
        )
        .child(icon(mark, 20., SAFE))
        .child(summary)
}

/// Omul a ales o variantă de la un add-on, iar ea e încă în listă.
fn other_chosen(state: &DetailsState) -> bool {
    let Some(chosen) = &state.versions.chosen else {
        return false;
    };
    for version in &state.versions.list {
        if &key(&version.play) == chosen {
            return true;
        }
    }
    false
}
