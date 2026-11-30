//! Un cadru pe placa video, pe Linux: o textură Vulkan a ferestrei (GPUI), a cărei
//! memorie o vede și OpenGL (GL_EXT_memory_object_fd). mpv desenează în ea printr-un
//! framebuffer, iar fereastra o arată fără ca pixelii să treacă prin procesor.

use std::os::fd::{AsRawFd, IntoRawFd};

use gpui::VideoTexture;

use crate::player_gl_fns::*;
use crate::player_gl_linux::Gl;
use crate::player_gl_linux_memory::*;

/// Un cadru gata, de dat ferestrei.
#[derive(Clone)]
pub struct VideoSurface(pub VideoTexture);

pub struct Target {
    pub framebuffer: u32,
    texture: VideoTexture,
    gl_texture: u32,
    memory: u32,
    fns: GlFns,
    memory_fns: MemoryFns,
}

impl Target {
    /// SAFETY: contextul `gl` e curent pe firul acesta.
    pub unsafe fn new(gl: &Gl, width: usize, height: usize) -> Option<Target> {
        let texture = gl.textures.create(width as u32, height as u32)?;
        if !gl.memory.same_device(&gl.fns, &texture.device_uuid()) {
            return None;
        }
        let mut target = Target {
            framebuffer: 0,
            texture,
            gl_texture: 0,
            memory: 0,
            fns: gl.fns,
            memory_fns: gl.memory,
        };
        let (fns, memory_fns) = (gl.fns, gl.memory);
        // Golim erorile vechi, ca să le vedem doar pe ale importului.
        for _ in 0..8 {
            if (fns.get_error)() == 0 {
                break;
            }
        }
        (memory_fns.create_memory_objects)(1, &mut target.memory);
        (memory_fns.memory_object_parameter_iv)(target.memory, DEDICATED_MEMORY_OBJECT, &1);
        let fd = target.texture.take_fd()?;
        let size = target.texture.memory_size();
        (memory_fns.import_memory_fd)(target.memory, size, HANDLE_TYPE_OPAQUE_FD, fd.as_raw_fd());
        if (fns.get_error)() != 0 {
            return None;
        }
        // Reușit: descriptorul e acum al lui OpenGL, care îl închide.
        let _ = fd.into_raw_fd();
        (fns.gen_textures)(1, &mut target.gl_texture);
        (fns.bind_texture)(TEXTURE_2D, target.gl_texture);
        (fns.tex_parameter_i)(TEXTURE_2D, TEXTURE_TILING, OPTIMAL_TILING);
        let (w, h) = (width as i32, height as i32);
        (memory_fns.tex_storage_mem_2d)(TEXTURE_2D, 1, RGBA8, w, h, target.memory, 0);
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
        (complete && (fns.get_error)() == 0).then_some(target)
    }

    /// Liber când nu-l mai ține altcineva: fereastra cât îl arată, GPUI cât îl desenează.
    pub fn is_free(&self) -> bool {
        !self.texture.is_shared()
    }

    pub fn surface(&self) -> VideoSurface {
        VideoSurface(self.texture.clone())
    }

    pub fn before_render(&mut self) -> bool {
        true
    }

    /// Vulkan citește textura abia după ce OpenGL a terminat de scris în ea.
    pub fn after_render(&mut self) {
        (self.fns.finish)();
    }
}

impl Drop for Target {
    fn drop(&mut self) {
        // Țintele trăiesc doar pe firul de randare, cu contextul curent; 0 nu e nimic.
        (self.fns.delete_framebuffers)(1, &self.framebuffer);
        (self.fns.delete_textures)(1, &self.gl_texture);
        (self.memory_fns.delete_memory_objects)(1, &self.memory);
    }
}
