//! Ce e în cardul actualizării (`update_card.rs`): progresul descărcării, cu
//! bară, MB și procent, sau, dacă n-a mers, mesajul și drumul spre pagina
//! release-ului.

use gpui::{
    ClickEvent, Context, Div, FontWeight, ParentElement, Styled, div, linear_color_stop,
    linear_gradient, px, relative, rgb, rgba,
};

use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::player_next::card_button;
use crate::series_chapters::TEXT_FAINT;
use crate::theme::{ACCENT, TEXT_MUTED, WARN};
use crate::update_state::NewVersion;

pub fn progress(new: &NewVersion, cx: &mut Context<Noctura>) -> Div {
    let (got, total) = new.bytes();
    let percent = new.percent();
    // Cu tot fișierul primit urmează verificarea și înlocuirea aplicației.
    let status = match total > 0 && got >= total {
        true => tr("Se instalează…"),
        false => tr("Se descarcă versiunea nouă"),
    };
    let amount = tr("{} MB din {} MB")
        .replacen("{}", &megabytes(got), 1)
        .replacen("{}", &megabytes(total), 1);
    let numbers = div()
        .mt(px(10.))
        .w_full()
        .flex()
        .justify_between()
        .text_size(px(13.))
        .text_color(rgb(TEXT_FAINT))
        .child(amount)
        .child(format!("{percent}%"));
    let hide = cx.listener(|noctura, _: &ClickEvent, _, cx| noctura.hide_update_card(cx));
    div()
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .child(line(status, TEXT_MUTED))
        .child(bar(percent))
        .child(numbers)
        .child(note(
            "Noctura se închide și pornește din nou singură, când e gata.",
        ))
        .child(
            div()
                .mt(px(24.))
                .child(card_button("update-hide", "Continuă în fundal", false).on_press(hide)),
        )
}

pub fn failure(new: &NewVersion, cx: &mut Context<Noctura>) -> Div {
    let page = new.release.page.clone();
    let open = cx.listener(move |_, _: &ClickEvent, _, cx| cx.open_url(&page));
    let close = cx.listener(|noctura, _: &ClickEvent, _, cx| noctura.hide_update_card(cx));
    let text = "Aplicația de acum a rămas neatinsă. Poți lua versiunea nouă de pe pagina ei.";
    div()
        .flex()
        .flex_col()
        .items_center()
        .child(line(tr("Actualizarea n-a mers"), WARN))
        .child(note(text))
        .child(
            div()
                .mt(px(24.))
                .flex()
                .gap(px(12.))
                .child(card_button("update-close", "Închide", false).on_press(close))
                .child(card_button("update-page", "Deschide pagina", true).on_press(open)),
        )
}

fn line(text: &str, color: u32) -> Div {
    div()
        .mt(px(8.))
        .text_size(px(15.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(color))
        .child(text.to_string())
}

fn note(text: &'static str) -> Div {
    div()
        .mt(px(18.))
        .text_size(px(13.))
        .text_color(rgb(TEXT_FAINT))
        .child(tr(text))
}

/// Pista gri și, peste ea, partea descărcată, cu un gradient în culoarea aplicației.
fn bar(percent: u64) -> Div {
    let glow = linear_gradient(
        90.,
        linear_color_stop(rgb(0xFFB088), 0.),
        linear_color_stop(rgb(ACCENT), 1.),
    );
    let fill = div()
        .h_full()
        .w(relative(percent as f32 / 100.))
        .rounded_full()
        .bg(glow);
    div()
        .mt(px(22.))
        .w_full()
        .h(px(8.))
        .rounded_full()
        .bg(rgba(0xFFFFFF1A))
        .overflow_hidden()
        .child(fill)
}

/// Cu o zecimală: „12.4”.
fn megabytes(bytes: u64) -> String {
    format!("{:.1}", bytes as f64 / 1_000_000.)
}
