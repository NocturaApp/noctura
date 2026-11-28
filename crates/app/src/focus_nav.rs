//! Lista butoanelor pe care se poate muta focusul cu săgețile sau cu gamepad-ul,
//! refăcută la fiecare desenare. GPUI nu ne spune unde au ajuns butoanele pe
//! ecran și nu ne lasă să trimitem click-uri „de mână”, așa că fiecare buton se
//! notează singur aici: cu marginile lui (printr-un `canvas` invizibil, care le
//! primește când se așază) și cu ce face la click. Ca în `layout.rs`, lista stă
//! în modul și se citește de oriunde, ca să n-o trecem prin fiecare funcție.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{App, Bounds, Canvas, ClickEvent, Pixels, ScrollHandle, Styled, Window, canvas};

use crate::focus_scroll::{below_cover, open_scrollers};

/// Ce face un buton când e apăsat. E `dyn` fiindcă fiecare buton are altă
/// funcție, iar lista trebuie să le țină pe toate împreună.
pub type Press = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Un loc pe care se poate pune focusul.
#[derive(Clone)]
pub struct Target {
    pub bounds: Bounds<Pixels>,
    /// Partea vizibilă: marginile tuturor containerelor care taie conținutul.
    /// GPUI nu o micșorează sub zero când ținta e ascunsă, deci marginile ei
    /// spun și atunci unde se termină zona vizibilă (vezi `focus_scroll.rs`).
    pub clip: Bounds<Pixels>,
    pub press: Press,
    /// Containerele derulabile în care stă ținta, cel mai dinăuntru la urmă.
    pub scrollers: Vec<ScrollHandle>,
    layer: usize,
}

struct Frame {
    targets: Vec<Target>,
    /// Câte straturi (meniuri, ferestre) acoperă ecranul în desenarea asta.
    layer: usize,
    /// Un câmp de text are focusul: săgețile și Backspace sunt ale lui.
    typing: bool,
}

thread_local! {
    static FRAME: RefCell<Frame> = const {
        RefCell::new(Frame { targets: Vec::new(), layer: 0, typing: false })
    };
}

/// La începutul fiecărei desenări (în `noctura_render.rs`), înainte să se noteze
/// țintele noi și containerele lor.
pub fn clear() {
    crate::focus_scroll::new_frame();
    FRAME.with_borrow_mut(|frame| {
        frame.targets.clear();
        frame.layer = 0;
        frame.typing = false;
    });
}

/// Notează o țintă; o cheamă pânza invizibilă din `focus_press.rs`.
pub fn remember(bounds: Bounds<Pixels>, press: Press, window: &mut Window) {
    let scrollers = open_scrollers();
    FRAME.with_borrow_mut(|frame| {
        let layer = frame.layer;
        let clip = below_cover(window.content_mask().bounds, layer);
        frame.targets.push(Target {
            bounds,
            clip,
            press,
            scrollers,
            layer,
        });
    });
}

/// Pusă pe fundalul unui meniu sau al unei ferestre (`overlay::backdrop`): tot
/// ce se notează după ea stă deasupra, iar ce e dedesubt nu se mai poate alege.
pub fn cover() -> Canvas<()> {
    let bump = |_: Bounds<Pixels>, _: &mut Window, _: &mut App| {
        FRAME.with_borrow_mut(|frame| frame.layer += 1);
    };
    canvas(bump, |_, _, _, _| {}).absolute()
}

/// Doar țintele de pe stratul de sus, din ultima desenare.
pub fn targets() -> Vec<Target> {
    FRAME.with_borrow(|frame| {
        let mut top = Vec::new();
        for target in &frame.targets {
            if target.layer == frame.layer {
                top.push(target.clone());
            }
        }
        top
    })
}

/// Câte straturi acoperă ecranul în desenarea asta; 0 e ecranul de bază.
pub fn layers() -> usize {
    FRAME.with_borrow(|frame| frame.layer)
}

/// Chemată de un câmp de text care are focusul, cât se desenează.
pub fn note_typing() {
    FRAME.with_borrow_mut(|frame| frame.typing = true);
}

pub fn typing() -> bool {
    FRAME.with_borrow(|frame| frame.typing)
}
