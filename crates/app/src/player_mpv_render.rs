//! Randarea unui cadru din mpv într-un buffer al nostru, în ordinea BGRA cerută
//! de GPUI, plus parametrii C cu care o cerem. Separat de `player_mpv_frame.rs`,
//! care decide când e nevoie de un cadru nou.

use std::ffi::{c_int, c_void};
use std::ptr;
use std::sync::Arc;

use gpui::RenderImage;
use image::{Frame, RgbaImage};

use crate::player_mpv_ffi::*;

/// Randează cadrul curent. GPUI ține imaginile în ordinea BGRA, deci îi cerem lui
/// mpv exact acest format; `RgbaImage` e doar containerul de octeți cerut de GPUI.
pub fn render(ctx: *mut MpvRenderContext, width: usize, height: usize) -> Option<Arc<RenderImage>> {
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
pub fn param(kind: c_int, data: *mut c_void) -> MpvRenderParam {
    MpvRenderParam { kind, data }
}

pub fn end() -> MpvRenderParam {
    MpvRenderParam {
        kind: PARAM_END,
        data: ptr::null_mut(),
    }
}
