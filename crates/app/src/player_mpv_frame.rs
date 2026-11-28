//! Cadrele filmului din mpv. Randarea „software” a mpv scrie fiecare cadru într-un
//! buffer al nostru, pe care îl dăm GPUI ca imagine. Când mpv are un cadru nou ne
//! anunță din firul lui; noi doar trimitem un semnal, iar ecranul se redesenează
//! pe firul principal (mpv interzice apeluri înapoi din acel callback).

use std::ffi::{c_int, c_void};
use std::ptr;
use std::sync::Arc;

use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use gpui::{RenderImage, Window};
use image::{Frame, RgbaImage};

use crate::player_mpv_ffi::*;

pub struct Picture {
    ctx: *mut MpvRenderContext,
    /// Capătul de trimitere al semnalului, ținut pe heap ca mpv să-l primească ca pointer.
    signal: *mut UnboundedSender<()>,
    receiver: Option<UnboundedReceiver<()>>,
    /// Ultimul cadru; îl redesenăm până vine altul și îl scoatem din GPU la schimbare.
    last: Option<Arc<RenderImage>>,
}

impl Picture {
    /// SAFETY: `mpv` trebuie să fie un player inițializat, care trăiește mai mult decât `Picture`.
    pub unsafe fn new(mpv: *mut MpvHandle) -> Option<Picture> {
        let mut ctx = ptr::null_mut();
        let mut params = [
            param(PARAM_API_TYPE, c"sw".as_ptr().cast_mut().cast()),
            end(),
        ];
        if unsafe { mpv_render_context_create(&mut ctx, mpv, params.as_mut_ptr()) } < 0 {
            return None;
        }
        let (sender, receiver) = unbounded();
        let signal = Box::into_raw(Box::new(sender));
        unsafe { mpv_render_context_set_update_callback(ctx, on_update, signal.cast()) };
        Some(Picture {
            ctx,
            signal,
            receiver: Some(receiver),
            last: None,
        })
    }

    /// Semnalul „a sosit un cadru nou”; îl ia o singură dată cine redesenează ecranul.
    pub fn take_signal(&mut self) -> Option<UnboundedReceiver<()>> {
        self.receiver.take()
    }

    /// Cadrul de arătat acum, randat la `width`×`height` dacă mpv are unul nou.
    pub fn frame(
        &mut self,
        width: usize,
        height: usize,
        window: &mut Window,
    ) -> Option<Arc<RenderImage>> {
        // SAFETY: `ctx` e valid până la `free`.
        let flags = unsafe { mpv_render_context_update(self.ctx) };
        let fresh = flags & UPDATE_FRAME != 0 && width > 0 && height > 0;
        if !fresh {
            return self.last.clone();
        }
        if let Some(image) = render(self.ctx, width, height) {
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

    /// SAFETY: se apelează o singură dată, înainte să fie distrus playerul mpv.
    /// După `mpv_render_context_free`, mpv nu mai cheamă `on_update`.
    pub unsafe fn free(&mut self) {
        unsafe {
            mpv_render_context_free(self.ctx);
            drop(Box::from_raw(self.signal));
        }
    }
}

/// Vine din firul mpv. Doar trimite semnalul; dacă ecranul s-a închis, nu face nimic.
extern "C" fn on_update(ctx: *mut c_void) {
    // SAFETY: `ctx` e `signal` din `Picture`, valabil până la `free`.
    let sender = unsafe { &*(ctx as *const UnboundedSender<()>) };
    let _ = sender.unbounded_send(());
}

/// Randează cadrul curent. GPUI ține imaginile în ordinea BGRA, deci îi cerem lui
/// mpv exact acest format; `RgbaImage` e doar containerul de octeți cerut de GPUI.
fn render(ctx: *mut MpvRenderContext, width: usize, height: usize) -> Option<Arc<RenderImage>> {
    let mut pixels = vec![0u8; width * height * 4];
    let mut size = [width as c_int, height as c_int];
    let mut stride = width * 4;
    // Nu așteptăm momentul exact al cadrului: suntem pe firul interfeței.
    let mut block: c_int = 0;
    let mut params = [
        param(PARAM_SW_SIZE, size.as_mut_ptr().cast()),
        param(PARAM_SW_FORMAT, c"bgra".as_ptr().cast_mut().cast()),
        param(PARAM_SW_STRIDE, ptr::from_mut(&mut stride).cast()),
        param(PARAM_SW_POINTER, pixels.as_mut_ptr().cast()),
        param(
            PARAM_BLOCK_FOR_TARGET_TIME,
            ptr::from_mut(&mut block).cast(),
        ),
        end(),
    ];
    // SAFETY: bufferul are exact `stride * height` octeți și trăiește cât apelul.
    if unsafe { mpv_render_context_render(ctx, params.as_mut_ptr()) } < 0 {
        return None;
    }
    let buffer = RgbaImage::from_raw(width as u32, height as u32, pixels)?;
    Some(Arc::new(RenderImage::new(vec![Frame::new(buffer)])))
}

/// mpv citește valoarea prin pointer; tipul ei îl dă `kind`.
fn param(kind: c_int, data: *mut c_void) -> MpvRenderParam {
    MpvRenderParam { kind, data }
}

fn end() -> MpvRenderParam {
    MpvRenderParam {
        kind: PARAM_END,
        data: ptr::null_mut(),
    }
}
