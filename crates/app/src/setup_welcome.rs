//! Primul pas: logo-ul mare, promisiunea aplicației și butonul „Începe”.
//! Rândurile apar unul după altul, ca o deschidere de film. Dedesubt stă
//! alegerea limbii.

use gpui::{
    AnimationElement, ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div, px, relative, rgb, rgba,
};

use crate::anim::fade_up_after;
use crate::icon::icon;
use crate::lang::tr;
use crate::menu_language::language_row;
use crate::setup_buttons::primary_button;
use crate::setup_nav::go_step;
use crate::swell::Swell;
use crate::theme::{ACCENT, SAFE, TEXT, TEXT_MUTED, TEXT_ON_ART};

/// `turn` vine din `SetupState`: un `id` nou reia animațiile la fiecare intrare.
pub fn welcome(turn: usize, cx: &mut Context<Swell>) -> Div {
    let start = primary_button("Începe")
        .child(icon("setup-arrow", 20., TEXT))
        .id("setup-start")
        .on_click(cx.listener(|swell, _: &ClickEvent, _, cx| go_step(swell, 1, cx)));
    let promises = div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(promise(
            turn,
            0,
            "setup-film",
            ACCENT,
            "Filme libere, din domeniul public sau cu licențe deschise.",
        ))
        .child(promise(
            turn,
            1,
            "play",
            ACCENT,
            "Pornesc imediat, cât timp se descarcă.",
        ))
        .child(promise(
            turn,
            2,
            "shield",
            SAFE,
            "Adresa ta IP rămâne ascunsă, prin VPN sau proxy.",
        ));

    div()
        .max_w(px(640.))
        .flex()
        .flex_col()
        .gap(px(28.))
        .child(fade_up_after(("setup-hi-logo", turn), 0, logo()))
        .child(fade_up_after(
            ("setup-hi-title", turn),
            140,
            // Lățime explicită: fără ea, înălțimea se măsoară pe un singur rând
            // și al doilea rând se suprapune peste promisiunile de dedesubt.
            div()
                .w_full()
                .text_size(px(30.))
                .line_height(relative(1.25))
                .font_weight(FontWeight::SEMIBOLD)
                .child(tr(
                    "Filme bune, gratuite și legale. Le pornești într-o clipă.",
                )),
        ))
        .child(promises)
        .child(fade_up_after(
            ("setup-hi-go", turn),
            760,
            div()
                .mt(px(8.))
                .flex()
                .items_center()
                .gap(px(20.))
                .child(start)
                .child(
                    div()
                        .text_size(px(14.))
                        .text_color(rgb(TEXT_MUTED))
                        .child(tr(
                            "Durează un minut. Poți schimba totul oricând din Setări.",
                        )),
                ),
        ))
        // Limba se alege chiar pe primul ecran, ca cine nu citește româna să
        // treacă pe engleză înainte de restul configurării. Rândul are marginea
        // lui de meniu; o anulăm, ca pastilele să stea aliniate cu butonul.
        .child(fade_up_after(
            ("setup-hi-language", turn),
            900,
            div().ml(px(-12.)).child(language_row(cx)),
        ))
}

fn logo() -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(18.))
        .child(icon("logo", 72., ACCENT))
        .child(
            div()
                .text_size(px(88.))
                .line_height(relative(1.))
                .font_weight(FontWeight::BOLD)
                .child("Swell"),
        )
}

/// Un rând al promisiunii; fiecare apare cu 120 ms după cel de dinainte.
fn promise(
    turn: usize,
    index: usize,
    icon_name: &str,
    color: u32,
    text: &'static str,
) -> AnimationElement<Div> {
    let badge = div()
        .size(px(36.))
        .flex_none()
        .rounded_full()
        .bg(rgba(0xFFFFFF14))
        .flex()
        .items_center()
        .justify_center()
        .child(icon(icon_name, 18., color));
    let row = div()
        .flex()
        .items_center()
        .gap(px(14.))
        .text_size(px(17.))
        .text_color(rgb(TEXT_ON_ART))
        .child(badge)
        .child(div().flex_1().min_w(px(0.)).child(tr(text)));
    let id = format!("setup-hi-promise-{index}-{turn}");
    fade_up_after(SharedString::from(id), 300 + 120 * index as u64, row)
}
