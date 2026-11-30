//! Randarea filmului pe placa video: mpv desenează cu OpenGL direct în cadrele
//! fiecărui sistem (`player_gl_platform.rs`), iar fereastra le arată fără copii
//! prin procesor. Pe Mac, față de randarea „software”, un cadru 4K HDR costă ~6 ms
//! în loc de ~18, desenăm la mărimea reală a ecranului (Retina), iar decodarea
//! rămâne pe placa video. Câteva cadre pe rând, ca mpv să nu scrie în cel de pe ecran.

use std::ffi::c_int;
use std::ptr;

pub use crate::player_gl_platform::VideoSurface;
use crate::player_gl_platform::{Gl, Target, proc_address};
use crate::player_mpv_ffi::*;
#[cfg(target_os = "macos")]
use crate::player_mpv_props::set_property;
use crate::player_mpv_render::{end, param};

/// Destule cât să fie mereu unul liber: cel gata, cel de pe ecran și cel din GPUI.
const MAX_TARGETS: usize = 4;

pub struct GlRender {
    // Țintele se distrug înaintea contextului (ordinea câmpurilor).
    targets: Vec<Target>,
    next: usize,
    size: (usize, usize),
    gl: Gl,
}

impl GlRender {
    /// `None` dacă OpenGL sau randarea mpv cu OpenGL nu pornesc.
    /// SAFETY: `mpv` e un player inițializat; contextul rămâne pe firul care cheamă.
    pub unsafe fn create(mpv: *mut MpvHandle) -> Option<(GlRender, *mut MpvRenderContext)> {
        let gl = Gl::new()?;
        // Un cadru mic de probă: dacă placa video nu-l poate împărți cu fereastra,
        // aflăm acum, cât mai putem randa pe procesor, nu la primul cadru.
        drop(unsafe { Target::new(&gl, 64, 64)? });
        let mut init = MpvOpenglInitParams {
            get_proc_address: proc_address,
            get_proc_address_ctx: ptr::null_mut(),
        };
        let mut params = [
            param(PARAM_API_TYPE, c"opengl".as_ptr().cast_mut().cast()),
            param(PARAM_OPENGL_INIT_PARAMS, ptr::from_mut(&mut init).cast()),
            end(),
        ];
        let mut ctx = ptr::null_mut();
        if unsafe { mpv_render_context_create(&mut ctx, mpv, params.as_mut_ptr()) } < 0 {
            return None;
        }
        // Cadrele decodate de VideoToolbox merg direct în OpenGL, fără copia în
        // memorie de care avea nevoie randarea „software” (`player_mpv.rs`). Pe
        // Linux și Windows contextul nostru nu e al ferestrei, deci păstrăm copia.
        #[cfg(target_os = "macos")]
        unsafe {
            set_property(mpv, "hwdec", "auto-safe")
        };
        let render = GlRender {
            targets: Vec::new(),
            next: 0,
            size: (0, 0),
            gl,
        };
        Some((render, ctx))
    }

    pub fn render(
        &mut self,
        ctx: *mut MpvRenderContext,
        width: usize,
        height: usize,
    ) -> Option<VideoSurface> {
        if self.size != (width, height) {
            self.targets.clear();
            self.size = (width, height);
        }
        let index = self.free_target()?;
        let target = &mut self.targets[index];
        let mut fbo = MpvOpenglFbo {
            fbo: target.framebuffer as c_int,
            w: width as c_int,
            h: height as c_int,
            internal_format: 0,
        };
        // Rândul 0 al bufferului e sus, cum îl vrea GPUI: deci fără întoarcere.
        let mut flip: c_int = 0;
        let mut block: c_int = 0;
        let mut params = [
            param(PARAM_OPENGL_FBO, ptr::from_mut(&mut fbo).cast()),
            param(PARAM_FLIP_Y, ptr::from_mut(&mut flip).cast()),
            param(
                PARAM_BLOCK_FOR_TARGET_TIME,
                ptr::from_mut(&mut block).cast(),
            ),
            end(),
        ];
        // Pe Windows, cadrul poate fi încă desenat de fereastră: îl sărim pe ăsta.
        if !target.before_render() {
            return None;
        }
        // SAFETY: contextul OpenGL e curent pe firul ăsta, iar ținta trăiește cât apelul.
        let status = unsafe { mpv_render_context_render(ctx, params.as_mut_ptr()) };
        // Și după o eroare: pe Windows ținta trebuie descuiată oricum.
        target.after_render();
        if status < 0 {
            return None;
        }
        Some(target.surface())
    }

    /// Următorul cadru liber, pe rând; unul nou dacă toate sunt ocupate.
    fn free_target(&mut self) -> Option<usize> {
        for step in 0..self.targets.len() {
            let index = (self.next + step) % self.targets.len();
            if self.targets[index].is_free() {
                self.next = index + 1;
                return Some(index);
            }
        }
        if self.targets.len() >= MAX_TARGETS {
            return None;
        }
        // SAFETY: contextul e curent pe firul ăsta din `create`.
        let target = unsafe { Target::new(&self.gl, self.size.0, self.size.1)? };
        self.targets.push(target);
        self.next = 0;
        Some(self.targets.len() - 1)
    }
}
