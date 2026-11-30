//! Un cadru pe placa video, pe Windows: o textură Direct3D 11 a ferestrei (GPUI),
//! deschisă pe dispozitivul nostru și legată la o textură OpenGL prin
//! WGL_NV_DX_interop2. mpv desenează în ea printr-un framebuffer, iar fereastra o
//! arată fără ca pixelii să treacă prin procesor.

use std::ffi::c_void;
use std::ptr;

use gpui::VideoTexture;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Graphics::Direct3D11::{ID3D11DeviceContext, ID3D11Texture2D};
use windows::core::Interface;

use crate::player_gl_fns::*;
use crate::player_gl_wgl::{ACCESS_WRITE_DISCARD, Handle, InteropFns};
use crate::player_gl_windows::Gl;
use crate::player_gl_windows_lock::FrameLock;

/// Un cadru gata, de dat ferestrei.
#[derive(Clone)]
pub struct VideoSurface(pub VideoTexture);

pub struct Target {
    pub framebuffer: u32,
    texture: VideoTexture,
    gl_texture: u32,
    /// Legătura dintre textura OpenGL și cea D3D11; nulă până reușește.
    object: Handle,
    interop: Handle,
    fns: GlFns,
    interop_fns: InteropFns,
    context: ID3D11DeviceContext,
    lock: FrameLock,
    // Ținem textura deschisă cât timp OpenGL desenează în ea.
    _shared: ID3D11Texture2D,
}

impl Target {
    /// SAFETY: contextul `gl` e curent pe firul acesta.
    pub unsafe fn new(gl: &Gl, width: usize, height: usize) -> Option<Target> {
        let texture = gl.textures.create(width as u32, height as u32)?;
        let handle = HANDLE(texture.shared_handle() as *mut c_void);
        let mut shared: Option<ID3D11Texture2D> = None;
        unsafe { gl.device.OpenSharedResource(handle, &mut shared).ok()? };
        let shared = shared?;
        let mut target = Target {
            framebuffer: 0,
            texture,
            gl_texture: 0,
            object: ptr::null_mut(),
            interop: gl.interop,
            fns: gl.fns,
            interop_fns: gl.interop_fns,
            context: gl.context.clone(),
            lock: FrameLock::new(&shared)?,
            _shared: shared.clone(),
        };
        let fns = gl.fns;
        (fns.gen_textures)(1, &mut target.gl_texture);
        let raw = shared.as_raw();
        let access = ACCESS_WRITE_DISCARD;
        target.object = (gl.interop_fns.register_object)(
            gl.interop,
            raw,
            target.gl_texture,
            TEXTURE_2D,
            access,
        );
        if target.object.is_null() {
            return None;
        }
        // Textura se poate lega la framebuffer doar cât e „încuiată” pentru OpenGL.
        if !target.before_render() {
            return None;
        }
        (fns.gen_framebuffers)(1, &mut target.framebuffer);
        (fns.bind_framebuffer)(FRAMEBUFFER, target.framebuffer);
        (fns.framebuffer_texture_2d)(
            FRAMEBUFFER,
            COLOR_ATTACHMENT0,
            TEXTURE_2D,
            target.gl_texture,
            0,
        );
        let complete = (fns.check_framebuffer_status)(FRAMEBUFFER) == FRAMEBUFFER_COMPLETE;
        target.after_render();
        complete.then_some(target)
    }

    /// Liber când nu-l mai ține altcineva: fereastra cât îl arată, GPUI cât îl desenează.
    pub fn is_free(&self) -> bool {
        !self.texture.is_shared()
    }

    pub fn surface(&self) -> VideoSurface {
        VideoSurface(self.texture.clone())
    }

    /// Ia cadrul pentru OpenGL: întâi lacătul față de GPUI, apoi încuierea WGL, cât
    /// textura e a lui OpenGL. Fals dacă GPUI n-a terminat cu ea: sărim cadrul.
    pub fn before_render(&mut self) -> bool {
        if !self.lock.acquire() {
            return false;
        }
        if (self.interop_fns.lock_objects)(self.interop, 1, &mut self.object) == 0 {
            self.lock.release();
            return false;
        }
        true
    }

    /// Descuiem în ordine inversă; `Flush` trimite tot ce a scris OpenGL, iar
    /// GPUI ia lacătul abia după ce placa video a terminat de scris.
    pub fn after_render(&mut self) {
        (self.interop_fns.unlock_objects)(self.interop, 1, &mut self.object);
        self.lock.release();
        // SAFETY: contextul D3D11 e al nostru și îl folosim doar pe firul ăsta.
        unsafe { self.context.Flush() };
    }
}

impl Drop for Target {
    fn drop(&mut self) {
        // Țintele trăiesc doar pe firul de randare, cu contextul curent; 0 nu e nimic.
        if !self.object.is_null() {
            (self.interop_fns.unregister_object)(self.interop, self.object);
        }
        (self.fns.delete_framebuffers)(1, &self.framebuffer);
        (self.fns.delete_textures)(1, &self.gl_texture);
    }
}
