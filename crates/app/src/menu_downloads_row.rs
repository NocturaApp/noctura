//! Un rând din meniul descărcărilor: miniatura titlului, numele, bara de progres,
//! ce face torrentul acum și butonul „Oprește”. Separat de
//! `menu_downloads.rs`, care așază rândurile în meniu.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ObjectFit, ParentElement, Styled,
    StyledImage, div, px, relative, rgb, rgba,
};
use noctura_torrent::{Doing, Download};

use crate::downloads_words::detail;
use crate::focus_press::OnPress;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::theme::{ACCENT, TEXT_MUTED};
use crate::thumbs::art_image;
use crate::tmdb_titles::card_title;

pub fn download_row(
    index: usize,
    d: &Download,
    noctura: &Noctura,
    cx: &mut Context<Noctura>,
) -> Div {
    let item = noctura.title_of_torrent(&d.info_hash);
    let name = match item {
        Some(item) => card_title(&item.id, &item.name),
        None => d.name.clone(),
    };
    // Fără titlu știut (sau cât poza se descarcă) rămâne un dreptunghi gol.
    let mut thumb = div()
        .w(px(80.))
        .h(px(45.))
        .flex_none()
        .rounded(px(6.))
        .overflow_hidden();
    thumb = thumb.bg(rgb(0x252D42));
    if let Some(picture) = item.and_then(|item| art_image(&item.art)) {
        thumb = thumb.child(picture.size_full().object_fit(ObjectFit::Cover));
    }
    let bar = div().h(px(4.)).rounded_full().bg(rgba(0xFFFFFF26)).child(
        div()
            .h_full()
            .w(relative(d.done as f32))
            .rounded_full()
            .bg(rgb(ACCENT)),
    );
    let text = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .text_size(px(14.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(name),
        )
        .child(bar)
        .child(
            div()
                .text_size(px(12.))
                .text_color(rgb(TEXT_MUTED))
                .child(detail(d)),
        );
    let row = div()
        .px(px(12.))
        .py(px(8.))
        .flex()
        .items_center()
        .gap(px(12.));
    let row = row.child(thumb).child(text);
    // „În player” nu se oprește de aici: îl eliberează playerul la ieșire.
    match d.doing {
        Doing::Seeding | Doing::Busy => row.child(stop_button(index, d.info_hash.clone(), cx)),
        Doing::Playing | Doing::Paused => row,
    }
}

/// „Oprește”: descărcarea trece pe pauză, iar un seed se termină acum, nu după o oră.
fn stop_button(
    index: usize,
    info_hash: String,
    cx: &mut Context<Noctura>,
) -> impl gpui::IntoElement {
    let stop =
        cx.listener(move |noctura, _: &ClickEvent, _, cx| noctura.stop_download(&info_hash, cx));
    div()
        .id(("stop-seed", index))
        .flex_none()
        .px(px(10.))
        .py(px(5.))
        .rounded_full()
        .bg(rgba(0xFFFFFF1A))
        .hover(|s| s.bg(rgba(0xFFFFFF33)))
        .cursor_pointer()
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(tr("Oprește"))
        .on_press(stop)
}
