//! libEGL pe Linux, încărcată când pornește primul film, nu legată de aplicație:
//! dacă lipsește (sau nu e niciun driver), filmul merge mai departe pe procesor.
//! Doar funcțiile de care are nevoie `player_gl_linux.rs`.

use std::ffi::{CStr, c_char, c_void};
use std::sync::OnceLock;

use libloading::Library;

pub type Display = *mut c_void;
pub type Config = *mut c_void;
pub type Context = *mut c_void;

pub const NONE: i32 = 0x3038;
pub const SURFACE_TYPE: i32 = 0x3033;
pub const RENDERABLE_TYPE: i32 = 0x3040;
pub const OPENGL_BIT: i32 = 0x0008;
pub const OPENGL_API: u32 = 0x30A2;
pub const CONTEXT_MAJOR_VERSION: i32 = 0x3098;
pub const CONTEXT_MINOR_VERSION: i32 = 0x30FB;
pub const CONTEXT_OPENGL_PROFILE_MASK: i32 = 0x30FD;
pub const CONTEXT_OPENGL_CORE_PROFILE_BIT: i32 = 0x0001;
/// Din EGL_MESA_platform_surfaceless: un ecran fără fereastră, doar pentru randare.
pub const PLATFORM_SURFACELESS_MESA: u32 = 0x31DD;

pub struct Egl {
    pub get_proc_address: extern "C" fn(*const c_char) -> *mut c_void,
    pub get_display: extern "C" fn(*mut c_void) -> Display,
    pub initialize: extern "C" fn(Display, *mut i32, *mut i32) -> u32,
    pub bind_api: extern "C" fn(u32) -> u32,
    pub choose_config: extern "C" fn(Display, *const i32, *mut Config, i32, *mut i32) -> u32,
    pub create_context: extern "C" fn(Display, Config, Context, *const i32) -> Context,
    pub destroy_context: extern "C" fn(Display, Context) -> u32,
    pub make_current: extern "C" fn(Display, *mut c_void, *mut c_void, Context) -> u32,
}

static EGL: OnceLock<Option<Egl>> = OnceLock::new();

/// Biblioteca, încărcată o singură dată pe tot procesul.
pub fn egl() -> Option<&'static Egl> {
    EGL.get_or_init(load).as_ref()
}

fn load() -> Option<Egl> {
    // SAFETY: libEGL e o bibliotecă de sistem, iar semnăturile sunt cele din `egl.h`.
    unsafe {
        // Rămâne încărcată cât trăiește procesul, deci funcțiile din ea sunt mereu bune.
        let library: &'static Library = Box::leak(Box::new(Library::new("libEGL.so.1").ok()?));
        Some(Egl {
            get_proc_address: *library.get(b"eglGetProcAddress\0").ok()?,
            get_display: *library.get(b"eglGetDisplay\0").ok()?,
            initialize: *library.get(b"eglInitialize\0").ok()?,
            bind_api: *library.get(b"eglBindAPI\0").ok()?,
            choose_config: *library.get(b"eglChooseConfig\0").ok()?,
            create_context: *library.get(b"eglCreateContext\0").ok()?,
            destroy_context: *library.get(b"eglDestroyContext\0").ok()?,
            make_current: *library.get(b"eglMakeCurrent\0").ok()?,
        })
    }
}

/// O funcție EGL sau OpenGL după nume; așa le caută și mpv.
pub fn lookup(name: &CStr) -> *mut c_void {
    match egl() {
        Some(egl) => (egl.get_proc_address)(name.as_ptr()),
        None => std::ptr::null_mut(),
    }
}
