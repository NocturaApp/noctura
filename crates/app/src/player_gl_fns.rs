//! Funcțiile OpenGL de care are nevoie randarea filmului pe placa video pe Linux și
//! Windows. Acolo nu le putem lega direct, ca pe Mac: le cerem după nume contextului
//! (EGL sau WGL), care le dă pe cele ale driverului plăcii video. Le chemăm doar pe
//! firul `noctura-video`, cu contextul curent, deci nu le mai marcăm `unsafe`.
// Pe Windows nu trebuie importată memoria, deci unele funcții sunt doar pentru Linux.
#![cfg_attr(windows, allow(dead_code))]

use std::ffi::{CStr, c_char, c_int, c_void};
use std::mem::transmute;

pub const TEXTURE_2D: u32 = 0x0DE1;
pub const RGBA8: u32 = 0x8058;
pub const FRAMEBUFFER: u32 = 0x8D40;
pub const COLOR_ATTACHMENT0: u32 = 0x8CE0;
pub const FRAMEBUFFER_COMPLETE: u32 = 0x8CD5;
pub const EXTENSIONS: u32 = 0x1F03;
pub const NUM_EXTENSIONS: u32 = 0x821D;

/// Cum se caută o funcție după nume în contextul curent.
pub type Lookup = fn(&CStr) -> *mut c_void;

#[derive(Clone, Copy)]
pub struct GlFns {
    pub gen_textures: extern "system" fn(c_int, *mut u32),
    pub delete_textures: extern "system" fn(c_int, *const u32),
    pub bind_texture: extern "system" fn(u32, u32),
    pub tex_parameter_i: extern "system" fn(u32, u32, c_int),
    pub gen_framebuffers: extern "system" fn(c_int, *mut u32),
    pub delete_framebuffers: extern "system" fn(c_int, *const u32),
    pub bind_framebuffer: extern "system" fn(u32, u32),
    pub framebuffer_texture_2d: extern "system" fn(u32, u32, u32, u32, c_int),
    pub check_framebuffer_status: extern "system" fn(u32) -> u32,
    pub get_error: extern "system" fn() -> u32,
    pub get_integer_v: extern "system" fn(u32, *mut c_int),
    pub get_string_i: extern "system" fn(u32, u32) -> *const c_char,
    pub finish: extern "system" fn(),
}

impl GlFns {
    /// `None` dacă lipsește vreuna (un driver OpenGL prea vechi).
    pub fn load(lookup: Lookup) -> Option<GlFns> {
        // SAFETY: fiecare pointer e al funcției OpenGL cu numele și semnătura de mai jos.
        unsafe {
            Some(GlFns {
                gen_textures: transmute(need(lookup, c"glGenTextures")?),
                delete_textures: transmute(need(lookup, c"glDeleteTextures")?),
                bind_texture: transmute(need(lookup, c"glBindTexture")?),
                tex_parameter_i: transmute(need(lookup, c"glTexParameteri")?),
                gen_framebuffers: transmute(need(lookup, c"glGenFramebuffers")?),
                delete_framebuffers: transmute(need(lookup, c"glDeleteFramebuffers")?),
                bind_framebuffer: transmute(need(lookup, c"glBindFramebuffer")?),
                framebuffer_texture_2d: transmute(need(lookup, c"glFramebufferTexture2D")?),
                check_framebuffer_status: transmute(need(lookup, c"glCheckFramebufferStatus")?),
                get_error: transmute(need(lookup, c"glGetError")?),
                get_integer_v: transmute(need(lookup, c"glGetIntegerv")?),
                get_string_i: transmute(need(lookup, c"glGetStringi")?),
                finish: transmute(need(lookup, c"glFinish")?),
            })
        }
    }

    /// Are driverul extensia `name` (de exemplu `GL_EXT_memory_object_fd`)?
    pub fn has_extension(&self, name: &str) -> bool {
        let mut count = 0;
        (self.get_integer_v)(NUM_EXTENSIONS, &mut count);
        for index in 0..count.max(0) as u32 {
            let text = (self.get_string_i)(EXTENSIONS, index);
            // SAFETY: OpenGL dă un text C valid pentru fiecare index sub `count`.
            if !text.is_null() && unsafe { CStr::from_ptr(text) }.to_bytes() == name.as_bytes() {
                return true;
            }
        }
        false
    }
}

/// Pointerul funcției, dacă driverul o are.
pub fn need(lookup: Lookup, name: &CStr) -> Option<*mut c_void> {
    let pointer = lookup(name);
    (!pointer.is_null()).then_some(pointer)
}
