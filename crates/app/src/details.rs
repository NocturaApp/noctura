//! Fereastra de detalii a unui titlu, deschisă peste Acasă la click pe un card
//! sau pe „Mai multe”. Se închide cu X, cu Escape sau la click în afara ei.

use gpui::{
    AnyWindowHandle, Context, Deferred, FocusHandle, InteractiveElement, KeyDownEvent, MouseButton,
    MouseDownEvent, ParentElement, StatefulInteractiveElement, Styled, Window, div, px, rgb,
};

use crate::anim::{fade, fade_up};
use crate::catalog::{Card, Details, Item};
use crate::details_body::body;
use crate::details_header::header;
use crate::focus_scroll::scroll_area;
use crate::layout;
use crate::noctura::Noctura;
use crate::overlay::{backdrop, window_layer};
use crate::theme::SURFACE;
use crate::thumb::Thumb;
use crate::versions::Versions;

/// Titlul deschis și butoanele apăsate în fereastră.
pub struct DetailsState {
    pub details: Details,
    /// Alte titluri din rândul sau din căutarea din care s-a deschis acesta.
    pub related: Vec<Card>,
    pub in_list: bool,
    pub keep: bool,
    /// Cresc la fiecare apăsare pe „Lista mea” și „Păstrează pe disc”, ca
    /// animația butonului să pornească din nou (vezi `details_toggle.rs`).
    pub list_turn: usize,
    pub keep_turn: usize,
    /// 👍 / 👎 și animațiile lor (`details_thumbs.rs`).
    pub thumb: Thumb,
    pub up_turn: usize,
    pub down_turn: usize,
    /// Variantele de redare din add-on-urile de stream-uri (`noctura_streams.rs`).
    pub versions: Versions,
    /// Episodul ales, ca index în `Meta::episodes`, pentru un serial.
    pub episode: usize,
    /// „Redă” din imaginea mare: cum sosesc variantele, pornește cea mai bună
    /// (`noctura_hero_play.rs`). E fereastra în care se deschide playerul.
    pub play_soon: Option<AnyWindowHandle>,
}

impl DetailsState {
    /// Metadatele vin mai târziu (`Noctura::fetch_meta`); până atunci se văd poza,
    /// numele și butoanele, care merg deja.
    pub fn new(item: Item) -> Self {
        DetailsState {
            details: Details {
                item,
                meta: None,
                loaded: false,
                watched: None,
            },
            related: Vec::new(),
            in_list: false,
            keep: false,
            list_turn: 0,
            keep_turn: 0,
            thumb: Thumb::None,
            up_turn: 0,
            down_turn: 0,
            versions: Versions::default(),
            episode: 0,
            play_soon: None,
        }
    }
}

pub fn details_layer(
    state: &DetailsState,
    focus: &FocusHandle,
    window: &Window,
    cx: &mut Context<Noctura>,
) -> Deferred {
    let close = cx.listener(|noctura, _: &MouseDownEvent, _, cx| noctura.close_details(cx));
    let escape = cx.listener(|noctura, event: &KeyDownEvent, _, cx| {
        if event.keystroke.key == "escape" {
            noctura.close_details(cx);
        }
    });

    // `block_mouse_except_scroll`: click-urile pe fereastră nu ajung la fundal
    // (care ar închide-o), dar rotița derulează în continuare lista.
    let dialog = div()
        // Pe ferestre mici fereastra ia toată lățimea, cu o margine mică.
        .w(px(dialog_width()))
        .flex_none()
        .rounded(px(12.))
        .overflow_hidden()
        .bg(rgb(SURFACE))
        .shadow_2xl()
        .block_mouse_except_scroll()
        .child(header(state, cx))
        .child(body(state, cx));

    let scroll = scroll_area("details-scroll")
        .track_focus(focus)
        .on_key_down(escape)
        .size_full()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .items_center()
        .px(px(margin()))
        .pt(px(margin()))
        .child(fade_up(state.details.item.id.clone(), 36., dialog))
        // GPUI nu ține cont de marginea de jos a unei zone care se derulează;
        // un bloc gol lasă același spațiu sub fereastră ca deasupra ei.
        .child(div().flex_none().h(px(margin())));

    // Fundalul se întunecă treptat, iar fereastra urcă în locul ei peste el.
    let layer = backdrop(window, 0x070A12E6)
        .on_mouse_down(MouseButton::Left, close)
        .child(scroll);
    window_layer(3, div().child(fade("details-backdrop", 220, layer)))
}

/// Marginea din jurul ferestrei de detalii.
fn margin() -> f32 {
    layout::pick(48., 16.)
}

/// Lățimea ferestrei: cel mult 940, mai puțin pe ferestre înguste. O știm dinainte
/// ca textele din ea să primească lățimi fixe (vezi `details_body.rs`).
pub fn dialog_width() -> f32 {
    (layout::width() - 2. * margin()).min(940.)
}
