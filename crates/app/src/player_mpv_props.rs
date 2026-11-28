//! Cum vorbim cu mpv: proprietăți (`pause`, `volume`, `time-pos`…) puse sau
//! citite după nume și comenzi ca `loadfile` sau `seek`. Toate primesc text în
//! Rust și îl transformă în șirurile C cerute de libmpv.

use std::ffi::{CString, c_char, c_int, c_void};
use std::ptr;

use crate::player_mpv::Video;
use crate::player_mpv_ffi::*;

impl Video {
    pub(crate) fn set(&self, name: &str, value: &str) {
        let (name, value) = (c_string(name), c_string(value));
        // SAFETY: șiruri C valide pe durata apelului.
        unsafe { mpv_set_property_string(self.mpv, name.as_ptr(), value.as_ptr()) };
    }

    pub(crate) fn command(&self, args: &[&str]) {
        let args: Vec<CString> = args.iter().map(|arg| c_string(arg)).collect();
        let mut pointers: Vec<*const c_char> = args.iter().map(|arg| arg.as_ptr()).collect();
        // mpv citește lista până la primul pointer nul.
        pointers.push(ptr::null());
        // SAFETY: lista și șirurile trăiesc pe durata apelului.
        unsafe { mpv_command(self.mpv, pointers.as_mut_ptr()) };
    }

    /// O proprietate numerică; 0 dacă încă nu există (de exemplu, înainte de încărcare).
    pub(crate) fn get_f64(&self, name: &str) -> f64 {
        let name = c_string(name);
        let mut value = 0f64;
        let out: *mut c_void = ptr::from_mut(&mut value).cast();
        // SAFETY: `out` arată spre un `f64`, cum cere `FORMAT_DOUBLE`.
        match unsafe { mpv_get_property(self.mpv, name.as_ptr(), FORMAT_DOUBLE, out) } {
            0.. => value,
            _ => 0.,
        }
    }

    /// O proprietate da/nu; „nu” dacă încă nu există.
    pub(crate) fn get_flag(&self, name: &str) -> bool {
        let name = c_string(name);
        let mut value: c_int = 0;
        let out: *mut c_void = ptr::from_mut(&mut value).cast();
        // SAFETY: `out` arată spre un `c_int`, cum cere `FORMAT_FLAG`.
        match unsafe { mpv_get_property(self.mpv, name.as_ptr(), FORMAT_FLAG, out) } {
            0.. => value != 0,
            _ => false,
        }
    }

    pub(crate) fn get_i64(&self, name: &str) -> i64 {
        let name = c_string(name);
        let mut value = 0i64;
        let out: *mut c_void = ptr::from_mut(&mut value).cast();
        // SAFETY: `out` arată spre un `i64`, cum cere `FORMAT_INT64`.
        match unsafe { mpv_get_property(self.mpv, name.as_ptr(), FORMAT_INT64, out) } {
            0.. => value,
            _ => 0,
        }
    }
}

/// Textele noastre nu conțin octetul 0, deci conversia nu poate eșua în practică.
pub(crate) fn c_string(text: &str) -> CString {
    CString::new(text).unwrap_or_default()
}

/// SAFETY: `mpv` e un player creat, încă neinițializat.
pub unsafe fn set_option(mpv: *mut MpvHandle, name: &str, value: &str) {
    let (name, value) = (c_string(name), c_string(value));
    unsafe { mpv_set_option_string(mpv, name.as_ptr(), value.as_ptr()) };
}
