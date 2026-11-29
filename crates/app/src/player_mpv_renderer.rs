//! Cum ajung cadrele de la mpv la fereastră. Pe Mac, pe placa video: OpenGL în
//! IOSurface (`player_mpv_render_gl.rs`). Altfel, sau dacă OpenGL nu pornește,
//! prin randarea „software” a mpv într-o imagine (`player_mpv_render.rs`).
//! Totul rulează pe firul `noctura-video` (`player_mpv_frame_thread.rs`).

use std::ptr;
use std::sync::Arc;

use gpui::RenderImage;

use crate::player_mpv_ffi::*;
use crate::player_mpv_render::{end, param, render};
#[cfg(target_os = "macos")]
use crate::player_mpv_render_gl::{GlRender, VideoSurface};

/// Un cadru gata de arătat.
#[derive(Clone)]
pub enum Frame {
    Image(Arc<RenderImage>),
    #[cfg(target_os = "macos")]
    Surface(VideoSurface),
}

/// Mărimile cerute de fereastră: pentru o imagine (cât filmul, cel mult 1080p)
/// și pentru placa video (cât fereastra, în pixeli reali).
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Sizes {
    pub image: (usize, usize),
    pub surface: (usize, usize),
}

pub enum Renderer {
    Software,
    #[cfg(target_os = "macos")]
    Gpu(GlRender),
}

impl Renderer {
    /// SAFETY: `mpv` e un player inițializat; contextul rămâne pe firul care cheamă.
    pub unsafe fn create(mpv: *mut MpvHandle) -> Option<(Renderer, *mut MpvRenderContext)> {
        #[cfg(target_os = "macos")]
        match unsafe { GlRender::create(mpv) } {
            Some((gl, ctx)) => return Some((Renderer::Gpu(gl), ctx)),
            None => eprintln!("noctura: OpenGL n-a pornit, randez filmul pe procesor"),
        }
        let mut ctx = ptr::null_mut();
        let mut params = [
            param(PARAM_API_TYPE, c"sw".as_ptr().cast_mut().cast()),
            end(),
        ];
        match unsafe { mpv_render_context_create(&mut ctx, mpv, params.as_mut_ptr()) } {
            0.. => Some((Renderer::Software, ctx)),
            _ => None,
        }
    }

    pub fn size(&self, sizes: Sizes) -> (usize, usize) {
        match self {
            Renderer::Software => sizes.image,
            #[cfg(target_os = "macos")]
            Renderer::Gpu(_) => sizes.surface,
        }
    }

    pub fn render(
        &mut self,
        ctx: *mut MpvRenderContext,
        (width, height): (usize, usize),
    ) -> Option<Frame> {
        match self {
            Renderer::Software => render(ctx, width, height).map(Frame::Image),
            #[cfg(target_os = "macos")]
            Renderer::Gpu(gl) => gl.render(ctx, width, height).map(Frame::Surface),
        }
    }
}
