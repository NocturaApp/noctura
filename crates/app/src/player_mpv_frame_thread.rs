//! Firul `noctura-video`: randează cadrele filmului cu randarea „software” a mpv,
//! în afara ferestrei, iar la final închide playerul. mpv permite randarea de pe
//! orice fir, dacă firul acela nu cheamă alte funcții libmpv cât merge filmul.
//! Închiderea stă tot aici, pentru că `mpv_render_context_free` și
//! `mpv_terminate_destroy` așteaptă după mpv, care poate fi ocupat secunde
//! întregi cu deschiderea filmului.

use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;

use futures::channel::mpsc::UnboundedSender;
use gpui::RenderImage;

use crate::player_mpv_ffi::*;
use crate::player_mpv_render::render;

/// De ce se trezește firul: mpv are un cadru nou sau fereastra vrea altă mărime;
/// ori playerul se închide.
pub enum Wake {
    Frame,
    Stop,
}

/// Ce împarte firul cu fereastra.
#[derive(Default)]
pub struct Shared {
    /// Mărimea cadrelor cerută de fereastră.
    size: Mutex<(usize, usize)>,
    /// Cel mai nou cadru gata, încă neluat de fereastră.
    ready: Mutex<Option<Arc<RenderImage>>>,
}

impl Shared {
    /// Fereastra vrea cadre de mărimea `size`. La schimbare trezim firul, ca să
    /// refacă și cadrul de acum (de exemplu, cu filmul pe pauză).
    pub fn want(&self, size: (usize, usize), wake: &Sender<Wake>) {
        let Ok(mut wanted) = self.size.lock() else {
            return;
        };
        if *wanted != size {
            *wanted = size;
            let _ = wake.send(Wake::Frame);
        }
    }

    pub fn take_ready(&self) -> Option<Arc<RenderImage>> {
        self.ready.lock().ok()?.take()
    }
}

/// Pointerii mpv de care are nevoie firul.
pub struct Handles {
    pub mpv: *mut MpvHandle,
    pub ctx: *mut MpvRenderContext,
    /// Capătul de canal dat lui mpv pentru `on_update` (`player_mpv_frame.rs`).
    pub for_mpv: *mut Sender<Wake>,
}

// SAFETY: după pornirea firului, fereastra nu mai folosește `ctx` și `for_mpv`,
// iar `mpv` îl folosește doar până trimite `Wake::Stop`.
unsafe impl Send for Handles {}

/// Pornește firul; `false` dacă sistemul nu l-a putut crea.
pub fn start(
    handles: Handles,
    wakes: Receiver<Wake>,
    shared: Arc<Shared>,
    redraw: UnboundedSender<()>,
) -> bool {
    let thread = thread::Builder::new().name("noctura-video".into());
    let run = move || {
        draw_frames(&handles, &wakes, &shared, &redraw);
        // SAFETY: bucla s-a oprit, deci nimic nu mai folosește pointerii.
        unsafe { close(handles) };
    };
    thread.spawn(run).is_ok()
}

fn draw_frames(
    handles: &Handles,
    wakes: &Receiver<Wake>,
    shared: &Shared,
    redraw: &UnboundedSender<()>,
) {
    let mut drawn = (0, 0);
    let mut has_frame = false;
    while let Ok(Wake::Frame) = wakes.recv() {
        // SAFETY: `ctx` e valid până la `close`.
        let flags = unsafe { mpv_render_context_update(handles.ctx) };
        let new_frame = flags & UPDATE_FRAME != 0;
        has_frame |= new_frame;
        let size = shared.size.lock().map(|size| *size).unwrap_or_default();
        // Fără mărime încă, cerem fereastrei un desen: abia atunci o află.
        if size.0 == 0 || size.1 == 0 {
            if new_frame {
                let _ = redraw.unbounded_send(());
            }
            continue;
        }
        if !has_frame || (!new_frame && size == drawn) {
            continue;
        }
        if let Some(image) = render(handles.ctx, size.0, size.1) {
            drawn = size;
            if let Ok(mut ready) = shared.ready.lock() {
                *ready = Some(image);
            }
            let _ = redraw.unbounded_send(());
        }
    }
}

/// Contextul de randare se eliberează înaintea playerului, cum cere mpv; după
/// eliberare, mpv nu mai cheamă `on_update`, deci putem arunca și canalul lui.
unsafe fn close(handles: Handles) {
    unsafe {
        mpv_render_context_free(handles.ctx);
        drop(Box::from_raw(handles.for_mpv));
        mpv_terminate_destroy(handles.mpv);
    }
}
