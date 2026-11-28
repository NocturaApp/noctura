//! Un card de 300×169 (16:9) dintr-un rând de pe Acasă. Detaliile și butoanele
//! apar doar la hover, ca pe Netflix, ca rândurile să rămână curate.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ObjectFit, ParentElement, Stateful,
    Styled, StyledImage, div, linear_color_stop, linear_gradient, px, relative, rgb, rgba,
};

use crate::card_parts::{circle_button, out_of_cache_badge, progress_bar};
use crate::catalog::Card;
use crate::focus_press::OnPress;
use crate::swell::Swell;
use crate::theme::{SURFACE, TEXT_ON_ART};
use crate::thumbs::art_image;

/// Colțurile rotunjite ale cardului; le folosesc și piesele din `card_parts`.
pub const RADIUS: f32 = 8.;

/// Click oriunde pe card deschide fereastra de detalii a titlului. Un titlu
/// început („Continuă vizionarea”) pornește direct de unde ai rămas, ca pe Netflix
/// (poziția o ia `Swell::start_movie` din istoric).
pub fn card(c: &Card, cx: &mut Context<Swell>) -> Stateful<Div> {
    let item = c.item.clone();
    let started = c.watched.is_some();
    let shade = linear_gradient(
        0.,
        linear_color_stop(rgba(0x000000D9), 0.),
        linear_color_stop(rgba(0x00000000), 0.6),
    );

    // GPUI taie copiii doar la marginea dreptunghiului, nu după colțurile rotunjite,
    // așa că fiecare strat își rotunjește singur colțurile. Pozele sunt decupate
    // dinainte la 16:9, ca `Cover` să nu le mărească peste marginea cardului.
    let mut el = div()
        .id(c.item.id.clone())
        .group("card")
        .relative()
        .flex_none()
        .w(px(300.))
        .h(px(169.))
        .overflow_hidden()
        .rounded(px(RADIUS))
        .bg(rgb(SURFACE))
        .cursor_pointer()
        .on_press(
            cx.listener(move |swell, _: &ClickEvent, window, cx| match started {
                true => swell.play(item.clone(), window, cx),
                false => swell.open_details(item.clone(), window, cx),
            }),
        );
    // Cât miniatura se descarcă, cardul rămâne doar cu fundalul și titlul.
    if let Some(picture) = art_image(&c.item.art) {
        el = el.child(
            picture
                .absolute()
                .size_full()
                .rounded(px(RADIUS))
                .object_fit(ObjectFit::Cover),
        );
    }
    el = el
        .child(div().absolute().size_full().rounded(px(RADIUS)).bg(shade))
        .child(caption(c));

    if c.out_of_cache {
        el = el.child(out_of_cache_badge());
    }
    if let Some(watched) = c.watched {
        el = el.child(progress_bar(watched.progress));
    }
    el
}

fn caption(c: &Card) -> Div {
    // La un titlu început, în locul anului și duratei apare cât a mai rămas.
    // La un episod, cardul spune și care e: „Cap. 4 · Rămas 8 min”.
    let info = match (c.watched, &c.item.episode) {
        (Some(watched), Some(episode)) => format!("{} · {}", episode.tag(), watched.left_on_card()),
        (Some(watched), None) => watched.left_on_card(),
        (None, _) => c.info.to_string(),
    };
    let on_hover = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(px(13.))
        .text_color(rgb(TEXT_ON_ART))
        .opacity(0.)
        .group_hover("card", |s| s.opacity(1.))
        .child(circle_button("play", true));
    // „Adaugă în listă” are sens doar pentru titlurile neîncepute.
    let on_hover = match c.watched {
        Some(_) => on_hover,
        None => on_hover.child(circle_button("plus", false)),
    };

    div()
        .absolute()
        .left(px(14.))
        .right(px(14.))
        .bottom(px(16.))
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .text_size(px(20.))
                .font_weight(FontWeight::BOLD)
                .line_height(relative(1.1))
                .child(c.item.name.clone()),
        )
        .child(on_hover.child(info))
}
