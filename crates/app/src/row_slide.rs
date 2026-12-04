//! Săgețile unui rând nu-l fac să sară dintr-odată: rândul alunecă spre locul
//! nou în vreo 300 ms, încetinind spre final, ca pe Netflix. O apăsare nouă în
//! timpul alunecării pornește de unde trebuia să ajungă cea veche, ca două
//! apăsări rapide să ducă două ecrane mai încolo.

use std::cell::Cell;
use std::time::Duration;

use gpui::Context;

use crate::focus_scroll::{set_sideways, sideways_target};
use crate::noctura::Noctura;

/// Un cadru la 60 de imagini pe secundă; 18 cadre fac cam 300 ms.
const FRAME: Duration = Duration::from_millis(16);
const FRAMES: u32 = 18;

thread_local! {
    /// Alunecarea în curs: numărul ei, rândul și unde trebuie să ajungă.
    /// Toate rulează pe firul interfeței, deci un `Cell` ajunge.
    static SLIDING: Cell<(u64, Option<(usize, f32)>)> = const { Cell::new((0, None)) };
}

pub fn slide_row(index: usize, step: f32, cx: &mut Context<Noctura>) {
    let (count, running) = SLIDING.get();
    let from_x = match running {
        Some((row, target)) if row == index => Some(target),
        _ => None,
    };
    let Some((start, target)) = sideways_target(("row", index), step, from_x) else {
        return;
    };
    let count = count + 1;
    SLIDING.set((count, Some((index, target))));
    cx.spawn(async move |noctura, cx| {
        for frame in 1..=FRAMES {
            cx.background_executor().timer(FRAME).await;
            // O apăsare mai nouă a preluat rândul.
            if SLIDING.get().0 != count {
                return;
            }
            let t = frame as f32 / FRAMES as f32;
            let eased = 1. - (1. - t).powi(3);
            set_sideways(("row", index), start + (target - start) * eased);
            if noctura.update(cx, |_, cx| cx.notify()).is_err() {
                return;
            }
        }
        SLIDING.set((count, None));
    })
    .detach();
}
