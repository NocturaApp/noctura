//! Un context OpenGL fără fereastră (EGL) pe Linux, pe firul de randare al filmului:
//! în el desenează mpv cadrele, direct în texturile Vulkan ale ferestrei
//! (`player_gl_linux_target.rs`). Orice pas care nu merge întoarce `None`, iar
//! filmul se randează atunci pe procesor, ca înainte.

use std::ffi::{CStr, c_char, c_void};
use std::ptr;

use gpui::VideoTextures;

use crate::player_gl_egl::*;
use crate::player_gl_fns::GlFns;
use crate::player_gl_linux_memory::MemoryFns;
use crate::player_gl_textures::textures;

pub struct Gl {
    pub textures: VideoTextures,
    pub fns: GlFns,
    pub memory: MemoryFns,
    display: Display,
    context: Context,
}

impl Gl {
    /// Creează contextul și îl face curent pe firul care cheamă.
    pub fn new() -> Option<Gl> {
        let textures = textures()?;
        let egl = egl()?;
        let display = open_display(egl)?;
        let context = create_context(egl, display)?;
        let none = ptr::null_mut();
        if (egl.make_current)(display, none, none, context) == 0 {
            (egl.destroy_context)(display, context);
            return None;
        }
        let gl = Gl {
            textures,
            fns: GlFns::load(lookup)?,
            memory: MemoryFns::load(lookup)?,
            display,
            context,
        };
        let shares = gl.fns.has_extension("GL_EXT_memory_object_fd");
        shares.then_some(gl)
    }
}

impl Drop for Gl {
    fn drop(&mut self) {
        if let Some(egl) = egl() {
            let none = ptr::null_mut();
            (egl.make_current)(self.display, none, none, ptr::null_mut());
            (egl.destroy_context)(self.display, self.context);
        }
    }
}

/// Mesa are un ecran fără fereastră; driverul NVIDIA, doar ecranul implicit.
fn open_display(egl: &Egl) -> Option<Display> {
    let get_platform = (egl.get_proc_address)(c"eglGetPlatformDisplayEXT".as_ptr());
    if !get_platform.is_null() {
        type GetPlatformDisplay = extern "C" fn(u32, *mut c_void, *const i32) -> Display;
        // SAFETY: funcția din EGL_EXT_platform_base, cu semnătura ei.
        let get_platform: GetPlatformDisplay = unsafe { std::mem::transmute(get_platform) };
        let display = get_platform(PLATFORM_SURFACELESS_MESA, ptr::null_mut(), [NONE].as_ptr());
        if !display.is_null() && (egl.initialize)(display, ptr::null_mut(), ptr::null_mut()) != 0 {
            return Some(display);
        }
    }
    let display = (egl.get_display)(ptr::null_mut());
    let ready =
        !display.is_null() && (egl.initialize)(display, ptr::null_mut(), ptr::null_mut()) != 0;
    ready.then_some(display)
}

/// OpenGL 3.2 „core”, ca pe Mac; fără suprafață, mpv desenează doar în texturi.
fn create_context(egl: &Egl, display: Display) -> Option<Context> {
    if (egl.bind_api)(OPENGL_API) == 0 {
        return None;
    }
    // `SURFACE_TYPE` 0: orice configurație, chiar și una fără ferestre.
    let wanted = [SURFACE_TYPE, 0, RENDERABLE_TYPE, OPENGL_BIT, NONE];
    let mut config = ptr::null_mut();
    let mut count = 0;
    let chosen = (egl.choose_config)(display, wanted.as_ptr(), &mut config, 1, &mut count);
    if chosen == 0 || count < 1 {
        return None;
    }
    let attributes = [
        CONTEXT_MAJOR_VERSION,
        3,
        CONTEXT_MINOR_VERSION,
        2,
        CONTEXT_OPENGL_PROFILE_MASK,
        CONTEXT_OPENGL_CORE_PROFILE_BIT,
        NONE,
    ];
    let context = (egl.create_context)(display, config, ptr::null_mut(), attributes.as_ptr());
    (!context.is_null()).then_some(context)
}

/// mpv cere funcțiile OpenGL după nume, de la EGL.
pub extern "C" fn proc_address(_ctx: *mut c_void, name: *const c_char) -> *mut c_void {
    // SAFETY: `name` e un text C de la mpv.
    lookup(unsafe { CStr::from_ptr(name) })
}
