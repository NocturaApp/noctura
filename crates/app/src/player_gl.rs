//! Un context OpenGL fără fereastră (CGL), pe firul de randare al filmului: în el
//! desenează mpv cadrele, direct pe placa video (`player_mpv_render_gl.rs`).
//! OpenGL e „depreciat” pe macOS, dar merge pe toate Mac-urile și e singura
//! randare pe placa video pe care o are libmpv acolo.

use std::ffi::{c_char, c_void};
use std::ptr;
use std::thread;

use crate::player_gl_ffi::*;

pub struct Gl {
    pub context: CglContext,
}

impl Gl {
    /// Creează contextul și îl face curent pe firul care cheamă.
    pub fn new() -> Option<Gl> {
        let attributes = [
            PFA_OPENGL_PROFILE,
            OPENGL_3_2_CORE,
            PFA_ACCELERATED,
            PFA_ALLOW_OFFLINE_RENDERERS,
            0,
        ];
        let mut format = ptr::null_mut();
        let mut count = 0;
        let mut context = ptr::null_mut();
        // SAFETY: lista de atribute se termină cu 0, iar pointerii sunt ai noștri.
        unsafe {
            if CGLChoosePixelFormat(attributes.as_ptr(), &mut format, &mut count) != 0
                || format.is_null()
            {
                return None;
            }
            let failed = CGLCreateContext(format, ptr::null_mut(), &mut context) != 0;
            CGLDestroyPixelFormat(format);
            if failed || context.is_null() {
                return None;
            }
            CGLSetCurrentContext(context);
        }
        Some(Gl { context })
    }
}

impl Drop for Gl {
    fn drop(&mut self) {
        // SAFETY: contextul e al nostru și nu-l mai folosește nimeni.
        unsafe {
            CGLSetCurrentContext(ptr::null_mut());
            CGLDestroyContext(self.context);
        }
    }
}

/// Primul context din proces încarcă driverul OpenGL (~75 ms; următoarele, sub
/// 5 ms). Îl facem la pornirea aplicației, pe alt fir, ca deschiderea playerului
/// să nu aștepte după driver.
pub fn warm_up() {
    let _ = thread::Builder::new()
        .name("noctura-gl".into())
        .spawn(|| drop(Gl::new()));
}

/// mpv cere funcțiile OpenGL după nume; sunt în framework-ul OpenGL, deja legat.
pub extern "C" fn proc_address(_ctx: *mut c_void, name: *const c_char) -> *mut c_void {
    // SAFETY: `name` e un text C de la mpv.
    unsafe { dlsym(RTLD_DEFAULT, name) }
}
