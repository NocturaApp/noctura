//! Funcțiile OpenGL pe Windows și cele din WGL_NV_DX_interop2, prin care OpenGL
//! desenează direct într-o textură Direct3D 11. Extensia o au driverele NVIDIA, AMD
//! și Intel; fără ea, filmul merge mai departe pe procesor.

use std::ffi::{CStr, c_void};
use std::mem::transmute;

use windows::Win32::Graphics::OpenGL::wglGetProcAddress;
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::core::{PCSTR, w};

use crate::player_gl_fns::need;

/// OpenGL doar scrie în textură, iar ce era în ea înainte nu contează.
pub const ACCESS_WRITE_DISCARD: u32 = 0x0002;

pub type Handle = *mut c_void;

#[derive(Clone, Copy)]
pub struct InteropFns {
    pub open_device: extern "system" fn(*mut c_void) -> Handle,
    pub close_device: extern "system" fn(Handle) -> i32,
    pub register_object: extern "system" fn(Handle, *mut c_void, u32, u32, u32) -> Handle,
    pub unregister_object: extern "system" fn(Handle, Handle) -> i32,
    pub lock_objects: extern "system" fn(Handle, i32, *mut Handle) -> i32,
    pub unlock_objects: extern "system" fn(Handle, i32, *mut Handle) -> i32,
}

impl InteropFns {
    /// Cu un context OpenGL curent; `None` dacă driverul n-are extensia.
    pub fn load() -> Option<InteropFns> {
        // SAFETY: fiecare pointer e al funcției WGL cu numele și semnătura de mai sus.
        unsafe {
            Some(InteropFns {
                open_device: transmute(need(lookup, c"wglDXOpenDeviceNV")?),
                close_device: transmute(need(lookup, c"wglDXCloseDeviceNV")?),
                register_object: transmute(need(lookup, c"wglDXRegisterObjectNV")?),
                unregister_object: transmute(need(lookup, c"wglDXUnregisterObjectNV")?),
                lock_objects: transmute(need(lookup, c"wglDXLockObjectsNV")?),
                unlock_objects: transmute(need(lookup, c"wglDXUnlockObjectsNV")?),
            })
        }
    }
}

/// O funcție OpenGL după nume. `wglGetProcAddress` le dă doar pe cele noi; pe cele
/// din OpenGL 1.1 (de exemplu `glGetError`) le are direct `opengl32.dll`.
pub fn lookup(name: &CStr) -> *mut c_void {
    let name = PCSTR(name.as_ptr().cast());
    // SAFETY: `name` e un text C valid cât ține apelul.
    unsafe {
        if let Some(function) = wglGetProcAddress(name) {
            // Unele drivere întorc 1, 2, 3 sau -1 în loc de „nu există”.
            let address = function as usize;
            if address > 3 && address != usize::MAX {
                return address as *mut c_void;
            }
        }
        let Ok(opengl) = GetModuleHandleW(w!("opengl32.dll")) else {
            return std::ptr::null_mut();
        };
        match GetProcAddress(opengl, name) {
            Some(function) => function as *mut c_void,
            None => std::ptr::null_mut(),
        }
    }
}
