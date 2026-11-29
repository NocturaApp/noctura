//! Contextul OpenGL de pe Windows. WGL îl vrea legat de o fereastră; folosim una
//! „doar pentru mesaje” (`HWND_MESSAGE`), care nu se vede și nu primește mesajele
//! trimise tuturor ferestrelor: firul de randare nu le citește, iar o fereastră
//! obișnuită ar ține pe loc programele care așteaptă răspuns de la toate.

use std::mem::size_of;

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{GetDC, HDC, ReleaseDC};
use windows::Win32::Graphics::OpenGL::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

pub struct Wgl {
    window: HWND,
    dc: HDC,
    context: HGLRC,
}

impl Wgl {
    /// SAFETY: contextul rămâne curent pe firul care cheamă.
    pub unsafe fn open() -> Option<Wgl> {
        unsafe {
            let window = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!("noctura-gl"),
                WS_POPUP,
                0,
                0,
                1,
                1,
                Some(HWND_MESSAGE),
                None,
                None,
                None,
            )
            .ok()?;
            let dc = GetDC(Some(window));
            let mut wgl = Wgl {
                window,
                dc,
                context: HGLRC::default(),
            };
            let format = PIXELFORMATDESCRIPTOR {
                nSize: size_of::<PIXELFORMATDESCRIPTOR>() as u16,
                nVersion: 1,
                dwFlags: PFD_DRAW_TO_WINDOW | PFD_SUPPORT_OPENGL | PFD_DOUBLEBUFFER,
                iPixelType: PFD_TYPE_RGBA,
                cColorBits: 32,
                ..Default::default()
            };
            let index = ChoosePixelFormat(dc, &format);
            if index == 0 {
                return None;
            }
            SetPixelFormat(dc, index, &format).ok()?;
            wgl.context = wglCreateContext(dc).ok()?;
            wglMakeCurrent(dc, wgl.context).ok()?;
            Some(wgl)
        }
    }
}

impl Drop for Wgl {
    fn drop(&mut self) {
        // SAFETY: fereastra și contextul sunt ale noastre și nu le mai folosește nimeni.
        unsafe {
            let _ = wglMakeCurrent(HDC::default(), HGLRC::default());
            if !self.context.is_invalid() {
                let _ = wglDeleteContext(self.context);
            }
            ReleaseDC(Some(self.window), self.dc);
            let _ = DestroyWindow(self.window);
        }
    }
}
