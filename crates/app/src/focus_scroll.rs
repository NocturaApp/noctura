//! Containerele care se derulează și aducerea țintei cu focus în ecran: un card
//! din dreapta rândului, un rând de sub fereastră. Fiecare container are un
//! `ScrollHandle`, prin care îi putem schimba poziția direct. Ca GPUI, uităm
//! poziția unui container care n-a mai fost desenat, ca la întoarcerea pe un
//! ecran acesta să pornească iar de sus.

use std::cell::RefCell;
use std::collections::HashMap;

use gpui::{
    App, Bounds, Div, ElementId, InteractiveElement, ParentElement, Pixels, Point, ScrollHandle,
    Stateful, StatefulInteractiveElement, Styled, Window, canvas, div, point, px,
};

use crate::focus_nav::Target;

/// Cât loc lăsăm între țintă și marginea zonei vizibile, ca să nu stea lipită de ea.
const MARGIN: f32 = 24.;

#[derive(Default)]
struct Scrollers {
    /// Pozițiile din desenarea trecută și cele folosite în desenarea asta.
    last: HashMap<ElementId, ScrollHandle>,
    now: HashMap<ElementId, ScrollHandle>,
    /// Containerele în care se află ce se așază acum, cel mai dinăuntru la urmă.
    open: Vec<ScrollHandle>,
    /// Câți pixeli de sus ai ferestrei acoperă o bară fixă peste conținut (Acasă).
    covered_top: f32,
}

thread_local! {
    static SCROLLERS: RefCell<Scrollers> = RefCell::new(Scrollers::default());
}

/// La începutul fiecărei desenări, odată cu `focus_nav::clear`.
pub fn new_frame() {
    SCROLLERS.with_borrow_mut(|s| {
        s.last = std::mem::take(&mut s.now);
        s.open.clear();
        s.covered_top = 0.;
    });
}

/// Un `div` cu `id` care se poate derula (`overflow_*_scroll` se pune după).
/// Trebuie creat cu funcția asta înainte de copii: semnul de început al
/// containerului e primul lui copil, iar sfârșitul vine după ultimul.
pub fn scroll_area(id: impl Into<ElementId>) -> Stateful<Div> {
    let id = id.into();
    let handle = SCROLLERS.with_borrow_mut(|s| {
        let handle = s.last.remove(&id).unwrap_or_default();
        s.now.insert(id.clone(), handle.clone());
        handle
    });
    let entered = handle.clone();
    let enter = move |_: Bounds<Pixels>, _: &mut Window, _: &mut App| {
        SCROLLERS.with_borrow_mut(|s| s.open.push(entered));
    };
    let leave = |_: Vec<Bounds<Pixels>>, _: &mut Window, _: &mut App| {
        SCROLLERS.with_borrow_mut(|s| s.open.pop());
    };
    div()
        .on_children_prepainted(leave)
        .child(canvas(enter, |_, _, _, _| {}).absolute())
        .id(id)
        .track_scroll(&handle)
}

/// Dacă containerul `id`, deja creat în desenarea asta, a fost derulat de sus.
/// GPUI redesenează ecranul la fiecare derulare, deci răspunsul e mereu proaspăt.
pub fn is_scrolled(id: impl Into<ElementId>) -> bool {
    scroll_offset(id).1 < 0.
}

/// Cât e derulat containerul `id` (x, y), deja creat în desenarea asta; negativ
/// când conținutul a urcat sau a mers spre stânga.
pub fn scroll_offset(id: impl Into<ElementId>) -> (f32, f32) {
    let id = id.into();
    SCROLLERS.with_borrow(|s| match s.now.get(&id) {
        Some(handle) => (f32::from(handle.offset().x), f32::from(handle.offset().y)),
        None => (0., 0.),
    })
}

/// Containerul `id` sare sus: un clic pe fila în care ești deja, ca la Netflix.
pub fn scroll_to_top(id: impl Into<ElementId>) {
    let id = id.into();
    SCROLLERS.with_borrow(|s| {
        if let Some(handle) = s.now.get(&id) {
            handle.set_offset(point(px(0.), px(0.)));
        }
    });
}

/// Săgețile unui rând: de unde pleacă și unde ajunge rândul, cam o lățime de
/// ecran spre dreapta (`step` 1) sau spre stânga (`step` -1), fără să treacă de
/// capete. `from_x` e locul de plecare dacă rândul încă alunecă spre el.
/// `None` când rândul e deja la capăt.
pub fn sideways_target(
    id: impl Into<ElementId>,
    step: f32,
    from_x: Option<f32>,
) -> Option<(f32, f32)> {
    let id = id.into();
    SCROLLERS.with_borrow(|s| {
        let handle = s.now.get(&id).or(s.last.get(&id))?;
        let now = f32::from(handle.offset().x);
        let width = f32::from(handle.bounds().size.width);
        let max = f32::from(handle.max_offset().width);
        let target = (from_x.unwrap_or(now) - step * width * 0.8).clamp(-max, 0.);
        ((target - now).abs() > 1.).then_some((now, target))
    })
}

/// Pune rândul la `x` (negativ: cât s-a derulat spre dreapta).
pub fn set_sideways(id: impl Into<ElementId>, x: f32) {
    let id = id.into();
    SCROLLERS.with_borrow(|s| {
        if let Some(handle) = s.now.get(&id).or(s.last.get(&id)) {
            handle.set_offset(point(px(x), handle.offset().y));
        }
    });
}

/// Se mai poate derula spre stânga și spre dreapta (după desenarea trecută).
pub fn sideways_room(id: impl Into<ElementId>) -> (bool, bool) {
    let id = id.into();
    SCROLLERS.with_borrow(|s| match s.now.get(&id).or(s.last.get(&id)) {
        Some(handle) => {
            let x = f32::from(handle.offset().x);
            let max = f32::from(handle.max_offset().width);
            (x < -1., x > -max + 1.)
        }
        None => (false, false),
    })
}

/// Pe Acasă meniul stă peste rânduri. Spus aici, focusul derulează rândul de
/// sus până iese de sub meniu, în loc să-l lase ascuns dedesubt.
pub fn cover_top(height: f32) {
    SCROLLERS.with_borrow_mut(|s| s.covered_top = height);
}

/// Partea vizibilă `clip`, fără fâșia acoperită de bara fixă. Doar pentru ce se
/// derulează pe ecranul de jos (`layer` 0): butoanele barei nu stau sub ea, iar
/// meniurile și ferestrele stau deasupra ei.
pub fn below_cover(mut clip: Bounds<Pixels>, layer: usize) -> Bounds<Pixels> {
    let (cover, scrolls) = SCROLLERS.with_borrow(|s| (px(s.covered_top), !s.open.is_empty()));
    if layer == 0 && scrolls && clip.top() < cover {
        clip.size.height -= cover - clip.top();
        clip.origin.y = cover;
    }
    clip
}

/// Containerele deschise acum; le ține minte fiecare țintă (`focus_nav.rs`).
pub fn open_scrollers() -> Vec<ScrollHandle> {
    SCROLLERS.with_borrow(|s| s.open.clone())
}

/// Derulează cât să se vadă toată ținta și întoarce cu cât s-a mutat ea pe ecran.
pub fn bring_into_view(target: &Target) -> Point<Pixels> {
    let (b, clip) = (target.bounds, target.clip);
    let dy = outside(b.top(), b.bottom(), clip.top(), clip.bottom());
    let dx = outside(b.left(), b.right(), clip.left(), clip.right());
    let moved_y = scroll(&target.scrollers, true, dy);
    let moved_x = scroll(&target.scrollers, false, dx);
    point(px(moved_x), px(moved_y))
}

/// Cu cât iese ținta (`start`–`end`) din zona vizibilă (`from`–`to`) pe o axă:
/// pozitiv dacă iese după capăt, negativ dacă iese înainte, 0 dacă se vede.
fn outside(start: Pixels, end: Pixels, from: Pixels, to: Pixels) -> f32 {
    let (start, end) = (f32::from(start), f32::from(end));
    let (from, to) = (f32::from(from), f32::from(to));
    if end > to + 0.5 {
        return end - to + MARGIN;
    }
    if start < from - 0.5 {
        return start - from - MARGIN;
    }
    0.
}

/// Mută cel mai dinăuntru container care se derulează pe axa asta. Poziția e
/// negativă când conținutul a urcat; nu trece de capetele conținutului.
fn scroll(scrollers: &[ScrollHandle], vertical: bool, by: f32) -> f32 {
    if by == 0. {
        return 0.;
    }
    for handle in scrollers.iter().rev() {
        let (offset, max) = (handle.offset(), handle.max_offset());
        let (old, room) = match vertical {
            true => (f32::from(offset.y), f32::from(max.height)),
            false => (f32::from(offset.x), f32::from(max.width)),
        };
        if room <= 0. {
            continue;
        }
        let new = (old - by).clamp(-room, 0.);
        match vertical {
            true => handle.set_offset(point(offset.x, px(new))),
            false => handle.set_offset(point(px(new), offset.y)),
        }
        return new - old;
    }
    0.
}
