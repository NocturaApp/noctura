//! Primul pas: logo-ul mare, promisiunea aplicației și butonul „Începe”.
//! Rândurile apar unul după altul, ca o deschidere de film. Dedesubt stă
//! alegerea limbii.

use gpui::{
    ClickEvent, Context, Div, FontWeight, InteractiveElement, ParentElement, Styled, Window, div,
    px, relative, rgb,
};

use crate::anim::fade_up_after;
use crate::focus_press::OnPress;
use crate::icon::icon;
use crate::lang::tr;
use crate::noctura::Noctura;
use crate::setup_buttons::primary_button;
use crate::setup_language::language_select;
use crate::setup_nav::go_step;
use crate::setup_welcome_parts::{logo, promises};
use crate::theme::{TEXT, TEXT_MUTED};

/// `turn` vine din `SetupState`: un `id` nou reia animațiile la fiecare intrare.
pub fn welcome(noctura: &Noctura, window: &Window, cx: &mut Context<Noctura>) -> Div {
    let turn = noctura.setup.turn;
    let start = primary_button("Începe")
        .child(icon("setup-arrow", 20., TEXT))
        .id("setup-start")
        .on_press(cx.listener(|noctura, _: &ClickEvent, _, cx| go_step(noctura, 1, cx)));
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
        .child(promises(turn))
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
        .child(fade_up_after(
            ("setup-hi-language", turn),
            900,
            language_select(noctura.setup.languages_open, window, cx),
        ))
}
