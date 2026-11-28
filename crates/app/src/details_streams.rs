//! Variantele de redare de la add-on-uri. Întâi se vede doar cea aleasă de
//! Noctura sau de om (`details_pick.rs`); „Altă sursă” deschide lista, câte un
//! rând (`details_stream_row.rs`): calitatea, fișierul, seederii, mărimea și add-on-ul. Click pe rând pornește varianta și o ține
//! minte pentru titlu (cu „Aleasă de tine” sub ea). Cele care se deschid doar în
//! afara aplicației (YouTube, site-uri) se arată, dar estompat.

use gpui::{
    ClickEvent, Context, Div, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, div, linear_color_stop, linear_gradient, px, rgb, rgba,
};

use crate::catalog::Origin;
use crate::details::DetailsState;
use crate::details_more::{more_button, shown_rows};
use crate::details_pick::picked;
use crate::details_quality::{ALL, quality_chips, shown_step, version_step};
use crate::details_stream_row::row_text;
use crate::details_versions::BOX;
use crate::focus_press::OnPress;
use crate::focus_scroll::scroll_area;
use crate::icon::icon;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::pick_group::key;
use crate::theme::{SURFACE, TEXT, TEXT_MUTED};
use crate::versions::{Version, Versions};

/// Cam patru rânduri și jumătate: se vede că lista continuă.
const LIST_HEIGHT: f32 = 380.;
/// Peste atâtea rânduri lista nu mai încape și primește estomparea de jos.
const MANY: usize = 4;
const FADE: f32 = 48.;

pub fn streams(state: &DetailsState, cx: &mut Context<Noctura>) -> Div {
    let versions = &state.versions;
    let mut list = div().flex().flex_col().gap(px(12.));
    if !versions.list.is_empty() {
        list = match versions.open {
            true => list
                .child(quality_chips(versions, cx))
                .child(all_rows(versions, cx)),
            false => picked(list, state, cx),
        };
    }
    let note = match (versions.loading, versions.list.is_empty()) {
        (true, _) => Some(tr("Se caută variante în add-on-uri…").to_string()),
        (false, false) => None,
        // Un titlu archive.org are oricum varianta de acolo, deci lipsa altora nu e o veste.
        (false, true) => match &state.details.item.origin {
            Origin::Archive => None,
            Origin::Addon { .. } if !state.details.loaded => {
                Some(tr("Se citesc detaliile…").to_string())
            }
            Origin::Addon { .. } => Some(nothing_note()),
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

/// Fără niciun add-on de stream-uri, omul trebuie să afle și de unde pune unul.
fn nothing_note() -> String {
    let missing = tr("Niciun add-on instalat nu are o variantă de redare pentru acest titlu.");
    let hint = tr("Poți adăuga un add-on de stream-uri din „{}”, în meniul profilului.")
        .replace("{}", &tr("Surse și add-on-uri"));
    format!("{missing} {hint}")
}

/// Titlul din add-on-uri la care căutarea s-a terminat fără nicio variantă:
/// „Redă” n-ar avea ce porni (`details_buttons.rs`, `noctura_play_details.rs`).
pub fn nothing_to_play(state: &DetailsState) -> bool {
    let addon = matches!(state.details.item.origin, Origin::Addon { .. });
    let versions = &state.versions;
    addon && state.details.loaded && !versions.loading && versions.list.is_empty()
}

/// Toate variantele treptei alese, după „Altă sursă”.
fn all_rows(versions: &Versions, cx: &mut Context<Noctura>) -> Div {
    let shown = shown_step(versions);
    // Pb lasă ultimul rând să urce deasupra estompării de jos.
    let mut rows = div().flex().flex_col().gap(px(8.)).pb(px(FADE));
    let mut count = 0;
    let limit = shown_rows(versions);
    for (index, version) in versions.list.iter().enumerate() {
        if shown != ALL && version_step(version) != shown {
            continue;
        }
        count += 1;
        if count > limit {
            continue;
        }
        let chosen = versions.chosen.as_deref() == Some(key(&version.play).as_str());
        rows = rows.child(row(index, version, chosen, cx));
    }
    if count > limit {
        rows = rows.child(more_button(count - limit, cx));
    }
    scroll_box(rows, count > MANY)
}

/// Torrentio dă zeci de variante; într-o casetă cu derulare proprie restul
/// ferestrei (descrierea, distribuția) nu se pierde sub ele. Estomparea de jos
/// arată că lista continuă; nu prinde clicuri, deci rândul de sub ea merge.
fn scroll_box(rows: Div, more: bool) -> Div {
    let scroll = scroll_area("details-versions-list")
        .max_h(px(LIST_HEIGHT))
        .overflow_y_scroll()
        .child(rows);
    let el = div().relative().child(scroll);
    if !more {
        return el;
    }
    // GPUI trimite derularea și listei, și paginii de sub ea, deci se mișcau
    // amândouă. Cât mouse-ul e peste o listă care se derulează, pagina stă.
    let el = el.on_scroll_wheel(|_, _, cx| cx.stop_propagation());
    let fade = linear_gradient(
        180.,
        linear_color_stop(rgba(SURFACE << 8), 0.),
        linear_color_stop(rgb(SURFACE), 1.),
    );
    el.child(
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .h(px(FADE))
            .bg(fade),
    )
}

/// `chosen`: varianta aleasă de om, pe care o pornește și „Redă”.
fn row(index: usize, version: &Version, chosen: bool, cx: &mut Context<Noctura>) -> Stateful<Div> {
    let (name, color) = match (chosen, version.playable()) {
        (true, _) => ("check", TEXT),
        (false, true) => ("play", TEXT),
        (false, false) => ("info", TEXT_MUTED),
    };
    let text = row_text(version, chosen, color);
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
        el = el.cursor_pointer().on_press(cx.listener(
            move |noctura, _: &ClickEvent, window, cx| noctura.play_version(index, window, cx),
        ));
    }
    el
}
