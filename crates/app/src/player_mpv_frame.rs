//! Cadrele filmului din mpv, de partea ferestrei. Le randează firul
//! `noctura-video` (`player_mpv_frame_thread.rs`); fereastra doar spune ce mărime
//! vrea și ia ultimul cadru gata, pe care îl dă GPUI ca imagine. Randarea
//! „software” costă 8-10 ms pe cadru (primul, peste 60 ms): pe firul ferestrei,
//! interfața pierdea timpul ăsta la fiecare cadru al filmului.

use std::ffi::c_void;
use std::ptr;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};

use futures::channel::mpsc::{UnboundedReceiver, unbounded};
use gpui::{RenderImage, Window};

use crate::player_mpv_ffi::*;
use crate::player_mpv_frame_thread::{Handles, Shared, Wake, start};
use crate::player_mpv_render::{end, param};

pub struct Picture {
    shared: Arc<Shared>,
    /// Trezește firul: altă mărime sau închiderea.
    wake: Sender<Wake>,
    /// Semnalul „e gata un cadru nou”; îl ia o singură dată cine redesenează ecranul.
    receiver: Option<UnboundedReceiver<()>>,
    /// Ultimul cadru; îl redesenăm până vine altul și îl scoatem din GPU la schimbare.
    last: Option<Arc<RenderImage>>,
}

impl Picture {
    /// Pornește randarea pentru playerul `mpv`. Dacă reușește, de închiderea
    /// lui `mpv` se ocupă firul de randare, după `close`.
    /// SAFETY: `mpv` trebuie să fie un player inițializat.
    pub unsafe fn new(mpv: *mut MpvHandle) -> Option<Picture> {
        let mut ctx = ptr::null_mut();
        let mut params = [
            param(PARAM_API_TYPE, c"sw".as_ptr().cast_mut().cast()),
            end(),
        ];
        if unsafe { mpv_render_context_create(&mut ctx, mpv, params.as_mut_ptr()) } < 0 {
            return None;
        }
        let (wake, wakes) = channel();
        let for_mpv = Box::into_raw(Box::new(wake.clone()));
        unsafe { mpv_render_context_set_update_callback(ctx, on_update, for_mpv.cast()) };
        let (redraw, receiver) = unbounded();
        let shared = Arc::new(Shared::default());
        let handles = Handles { mpv, ctx, for_mpv };
        if !start(handles, wakes, shared.clone(), redraw) {
            // SAFETY: firul n-a pornit, deci pointerii sunt tot ai noștri.
            unsafe {
                mpv_render_context_free(ctx);
                drop(Box::from_raw(for_mpv));
            }
            return None;
        }
        Some(Picture {
            shared,
            wake,
            receiver: Some(receiver),
            last: None,
        })
    }

    pub fn take_signal(&mut self) -> Option<UnboundedReceiver<()>> {
        self.receiver.take()
    }

    /// Cadrul de arătat acum; firul randează următoarele la `width`×`height`.
    pub fn frame(
        &mut self,
        width: usize,
        height: usize,
        window: &mut Window,
    ) -> Option<Arc<RenderImage>> {
        self.shared.want((width, height), &self.wake);
        if let Some(image) = self.shared.take_ready() {
            self.forget(window);
            self.last = Some(image);
        }
        self.last.clone()
    }

    /// Scoate ultimul cadru din memoria GPU a ferestrei, altfel s-ar aduna acolo.
    pub fn forget(&mut self, window: &mut Window) {
        if let Some(old) = self.last.take() {
            let _ = window.drop_image(old);
        }
    }

    /// Închide playerul pe firul de randare, fără să aștepte fereastra după el.
    /// După asta, playerul mpv nu mai poate fi folosit.
    pub fn close(&self) {
        let _ = self.wake.send(Wake::Stop);
    }
}

/// Vine din firul mpv: doar trezește firul de randare.
extern "C" fn on_update(ctx: *mut c_void) {
    // SAFETY: `ctx` e `for_mpv` din `Picture::new`, valabil până la `close`.
    let wake = unsafe { &*(ctx as *const Sender<Wake>) };
    let _ = wake.send(Wake::Frame);
}
