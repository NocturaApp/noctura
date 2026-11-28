//! Sursa din fereastra de detalii, înainte de „Altă sursă”: un singur rând cu
//! varianta pe care o pornește „Redă” (aleasă de om sau de Noctura), apoi
//! butonul care deschide lista întreagă. Cei mai mulți oameni nu vor să aleagă
//! dintre zeci de fișiere; cine vrea alt fișier îl are la un click.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Stateful, Styled, div, px, rgb,
};

use crate::catalog::Origin;
use crate::details::DetailsState;
use crate::details_stream_row::row_text;
use crate::details_versions::BOX;
use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::pick_group::key;
use crate::theme::{SAFE, TEXT, TEXT_MUTED};
use crate::versions::{Version, Versions};

pub fn picked(mut list: Div, state: &DetailsState, cx: &mut Context<Noctura>) -> Div {
    let versions = &state.versions;
    // Un titlu de pe archive.org pornește de acolo dacă omul n-a ales altceva;
    // caseta lui stă deja deasupra, deci acolo nu arătăm alegerea lui Noctura.
    let addon = matches!(state.details.item.origin, Origin::Addon { .. });
    let chosen = find(versions, versions.chosen.as_deref());
    let best = match addon {
        true => find(versions, versions.best.as_deref()),
        false => None,
    };
    // Varianta aleasă de om, dacă add-on-ul o mai dă; altfel cea a lui Noctura.
    let shown = match (chosen, best) {
        (Some(version), _) => Some((version, tr("Aleasă de tine"))),
        (None, Some(version)) => Some((version, tr("Aleasă de Noctura"))),
        (None, None) => None,
    };
    if let Some((version, heading)) = shown {
        list = list
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(rgb(TEXT_MUTED))
                    .child(heading),
            )
            .child(picked_row(&version, cx));
    }
    list.child(other_button(versions.list.len(), cx))
}

fn find(versions: &Versions, wanted: Option<&str>) -> Option<Version> {
    let wanted = wanted?;
    for version in &versions.list {
        if key(&version.play) == wanted {
            return Some(version.clone());
        }
    }
    None
}

/// Click pornește varianta, ca „Redă” de sus.
fn picked_row(version: &Version, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let play = cx.listener(|noctura, _: &ClickEvent, window, cx| noctura.play_details(window, cx));
    div()
        .id("details-picked")
        .px(px(18.))
        .py(px(12.))
        .flex()
        .items_center()
        .gap(px(12.))
        .rounded(px(10.))
        .bg(rgb(BOX))
        .cursor_pointer()
        .on_press(play)
        .child(icon("check", 20., SAFE))
        .child(row_text(version, false, TEXT))
}

/// „Altă sursă · 47”: deschide lista cu toate variantele.
fn other_button(count: usize, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let open = cx.listener(|noctura, _: &ClickEvent, _, cx| {
        if let Some(state) = &mut noctura.details {
            state.versions.open = true;
        }
        cx.notify();
    });
    div()
        .id("details-other-source")
        .py(px(12.))
        .flex()
        .justify_center()
        .rounded(px(10.))
        .bg(rgb(BOX))
        .cursor_pointer()
        .text_size(px(14.))
        .text_color(rgb(TEXT))
        .child(format!("{} · {count}", tr("Altă sursă")))
        .on_press(open)
}
