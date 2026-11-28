//! Bara de sus și cea de jos a configurării: logo-ul, punctele cu pașii și
//! butoanele „Înapoi” / „Continuă”. Tot aici se schimbă pasul și se încheie
//! configurarea, ca un pas să nu aibă nevoie să știe de ceilalți.

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, ClickEvent, Context, Div, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Styled, Window, div, ease_out_quint, px, rgb, rgba,
};

use crate::focus_press::OnPress;
use crate::icon::{app_icon, icon};
use crate::lang::tr;
use crate::noctura::{Noctura, Screen};
use crate::setup::{STEPS, SetupState, mark_done};
use crate::setup_buttons::{ghost_button, primary_button};
use crate::setup_taste::TASTE_STEP;
use crate::theme::{ACCENT, TEXT, TEXT_MUTED};
use crate::window_buttons::left_room;

/// Pasul „Protecția IP” (`setup_network.rs`).
const NETWORK_STEP: usize = 1;
const SOURCES_STEP: usize = 3;

pub fn go_step(noctura: &mut Noctura, step: usize, cx: &mut Context<Noctura>) {
    noctura.setup.from = noctura.setup.step;
    noctura.setup.step = step;
    noctura.setup.turn += 1;
    // Un formular de profil lăsat deschis pe „Cine se uită?” nu trece la alt pas.
    // Dacă are un nume, profilul se păstrează: omul a apăsat „Continuă” în loc de „Salvează”.
    if noctura.viewers.form.open {
        noctura.store_viewer_form(cx);
    }
    noctura.viewers.form.open = false;
    // Modul de rețea se aplică de obicei după ce ieși din configurare
    // (`noctura_net.rs`). Pașii următori cer însă deja filme de pe internet, iar pe
    // drumul vechi (VPN, implicit) ele nu vin fără VPN pornit, deci îl aplicăm acum.
    let wanted = noctura.prefs.network();
    if noctura.setup.from == NETWORK_STEP && wanted != noctura.network {
        noctura.apply_network(wanted, cx);
    }
    // Listele de add-on-uri se cer abia când omul ajunge la pasul cu sursele.
    if step == SOURCES_STEP {
        noctura.load_addon_lists(cx);
    }
    if step == TASTE_STEP {
        noctura.prepare_taste_step(cx);
    }
    cx.notify();
}

/// „Intră în Noctura”: ține minte că s-a terminat și pregătește pasul 0, pentru
/// cazul în care configurarea e refăcută din meniul profilului.
fn finish(noctura: &mut Noctura, window: &mut Window, cx: &mut Context<Noctura>) {
    mark_done();
    noctura.setup.from = 0;
    noctura.setup.step = 0;
    noctura.setup.turn += 1;
    noctura.go(Screen::Home, window, cx);
}

/// Logo-ul mic în stânga, după butoanele ferestrei de pe macOS.
pub fn top_bar(state: &SetupState, window: &Window) -> Div {
    let bar = div()
        .h(px(crate::layout::pick(84., 64.)))
        .flex_none()
        .pl(px(left_room(window, 96., crate::layout::side())))
        .flex()
        .items_center();
    // Pe primul pas logo-ul mare e chiar în mijlocul ecranului.
    if state.step == 0 {
        return bar;
    }
    bar.gap(px(10.)).child(app_icon(26.)).child(
        div()
            .text_size(px(22.))
            .font_weight(FontWeight::BOLD)
            .child("Noctura"),
    )
}

pub fn footer(state: &SetupState, cx: &mut Context<Noctura>) -> Div {
    let bar = div()
        .h(px(104.))
        .flex_none()
        .px(px(96.))
        .flex()
        .items_center()
        .gap(px(16.));
    if state.step == 0 {
        return bar;
    }
    let step = state.step;
    let back = ghost_button("Înapoi").id("setup-back").on_press(
        cx.listener(move |noctura, _: &ClickEvent, _, cx| go_step(noctura, step - 1, cx)),
    );
    let next = match step + 1 < STEPS {
        true => primary_button("Continuă")
            .child(icon("setup-arrow", 20., TEXT))
            .id("setup-next")
            .on_press(
                cx.listener(move |noctura, _: &ClickEvent, _, cx| go_step(noctura, step + 1, cx)),
            ),
        false => primary_button("Intră în Noctura")
            .child(icon("play", 20., TEXT))
            .id("setup-finish")
            .on_press(
                cx.listener(|noctura, _: &ClickEvent, window, cx| finish(noctura, window, cx)),
            ),
    };
    bar.child(dots(state))
        .child(div().flex_1())
        .child(back)
        .child(next)
}

/// Câte un punct pe pas; cel curent se lungește într-o pastilă coral.
fn dots(state: &SetupState) -> Div {
    let mut row = div().flex().items_center().gap(px(8.));
    for i in 0..STEPS {
        let dot = div().h(px(8.)).w(px(8.)).rounded_full();
        if i == state.step {
            row = row.child(growing(dot.bg(rgb(ACCENT)), state.turn));
            continue;
        }
        let color = match i < state.step {
            true => rgba(0xFF7A5999),
            false => rgba(0x4A536BFF),
        };
        row = row.child(dot.bg(color));
    }
    row.child(
        div()
            .ml(px(8.))
            .text_size(px(14.))
            .text_color(rgb(TEXT_MUTED))
            .child(
                tr("Pasul {pas} din {total}")
                    .replace("{pas}", &(state.step + 1).to_string())
                    .replace("{total}", &STEPS.to_string()),
            ),
    )
}

fn growing(dot: Div, turn: usize) -> impl IntoElement {
    let animation = Animation::new(Duration::from_millis(420)).with_easing(ease_out_quint());
    dot.with_animation(("setup-dot", turn), animation, |el, t| {
        el.w(px(8. + 24. * t))
    })
}
