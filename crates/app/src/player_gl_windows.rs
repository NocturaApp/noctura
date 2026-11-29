//! Un context OpenGL pe Windows (WGL), pe firul de randare al filmului: în el
//! desenează mpv cadrele, direct în texturile Direct3D 11 ale ferestrei
//! (`player_gl_windows_target.rs`). Pentru asta deschidem un dispozitiv D3D11 al
//! nostru, pe aceeași placă video ca GPUI. Orice pas care nu merge întoarce `None`,
//! iar filmul se randează atunci pe procesor, ca înainte.

use std::ffi::{CStr, c_char, c_void};

use gpui::VideoTextures;
use windows::Win32::Foundation::{HMODULE, LUID};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIAdapter, IDXGIFactory4};
use windows::core::Interface;

use crate::player_gl_fns::GlFns;
use crate::player_gl_textures::textures;
use crate::player_gl_wgl::{Handle, InteropFns, lookup};
use crate::player_gl_wgl_context::Wgl;

pub struct Gl {
    pub textures: VideoTextures,
    pub fns: GlFns,
    pub interop_fns: InteropFns,
    /// Dispozitivul D3D11 de mai jos, deschis pentru OpenGL.
    pub interop: Handle,
    pub device: ID3D11Device,
    pub context: ID3D11DeviceContext,
    // Ultimul: contextul OpenGL se închide după tot restul.
    _wgl: Wgl,
}

impl Gl {
    /// Creează contextul și îl face curent pe firul care cheamă.
    pub fn new() -> Option<Gl> {
        let textures = textures()?;
        // SAFETY: obiectele D3D11 și WGL sunt ale noastre și rămân pe firul ăsta.
        unsafe {
            let (device, context) = open_device(textures.adapter_luid())?;
            let wgl = Wgl::open()?;
            let fns = GlFns::load(lookup)?;
            let interop_fns = InteropFns::load()?;
            let interop = (interop_fns.open_device)(device.as_raw());
            if interop.is_null() {
                return None;
            }
            Some(Gl {
                textures,
                fns,
                interop_fns,
                interop,
                device,
                context,
                _wgl: wgl,
            })
        }
    }
}

impl Drop for Gl {
    fn drop(&mut self) {
        (self.interop_fns.close_device)(self.interop);
    }
}

/// Un dispozitiv D3D11 pe placa video a ferestrei: texturile ei se pot deschide
/// doar pe aceeași placă.
unsafe fn open_device((low, high): (u32, i32)) -> Option<(ID3D11Device, ID3D11DeviceContext)> {
    let luid = LUID {
        LowPart: low,
        HighPart: high,
    };
    let (mut device, mut context) = (None, None);
    unsafe {
        let factory: IDXGIFactory4 = CreateDXGIFactory1().ok()?;
        let adapter: IDXGIAdapter = factory.EnumAdapterByLuid(luid).ok()?;
        D3D11CreateDevice(
            &adapter,
            D3D_DRIVER_TYPE_UNKNOWN,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_FLAG(0),
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            Some(&mut context),
        )
        .ok()?;
    }
    Some((device?, context?))
}

/// mpv cere funcțiile OpenGL după nume.
pub extern "C" fn proc_address(_ctx: *mut c_void, name: *const c_char) -> *mut c_void {
    // SAFETY: `name` e un text C de la mpv.
    lookup(unsafe { CStr::from_ptr(name) })
}
