//! Noctura patch: textures that the app draws video frames into with OpenGL and that
//! GPUI shows with `surface()`, so no frame passes through the CPU. The texture's
//! memory is exported as an opaque fd (see `create_exported_texture` in
//! patches/blade-graphics), which OpenGL imports with GL_EXT_memory_object_fd.

use blade_graphics as gpu;
use std::os::fd::{FromRawFd, OwnedFd};
use std::sync::{Arc, Mutex};

/// Textures dropped by the app, destroyed by the renderer once the GPU is done
/// with them (see `BladeRenderer::draw`).
pub(crate) type Graveyard = Arc<Mutex<Vec<(gpu::ExportedTexture, gpu::TextureView)>>>;

/// Makes video textures for one window. Cheap to clone and usable from any thread.
#[derive(Clone)]
pub struct VideoTextures {
    pub(crate) gpu: Arc<gpu::Context>,
    pub(crate) graveyard: Graveyard,
}

/// A texture to draw a video frame into. Clones share the same texture.
#[derive(Clone)]
pub struct VideoTexture(Arc<Inner>);

struct Inner {
    exported: gpu::ExportedTexture,
    view: gpu::TextureView,
    fd: Mutex<Option<OwnedFd>>,
    width: u32,
    height: u32,
    graveyard: Graveyard,
}

impl VideoTextures {
    /// An RGBA8 texture, or `None` when the driver can't export one.
    pub fn create(&self, width: u32, height: u32) -> Option<VideoTexture> {
        let format = gpu::TextureFormat::Rgba8Unorm;
        let size = gpu::Extent {
            width,
            height,
            depth: 1,
        };
        let usage = gpu::TextureUsage::RESOURCE | gpu::TextureUsage::TARGET;
        let exported = self
            .gpu
            .create_exported_texture("video", format, size, usage)?;
        // SAFETY: the fd is new and nobody else owns it.
        let fd = unsafe { OwnedFd::from_raw_fd(exported.fd) };
        let view = self.gpu.create_texture_view(
            exported.texture,
            gpu::TextureViewDesc {
                name: "video",
                format,
                dimension: gpu::ViewDimension::D2,
                subresources: &Default::default(),
            },
        );
        self.init_layout(exported.texture);
        Some(VideoTexture(Arc::new(Inner {
            exported,
            view,
            fd: Mutex::new(Some(fd)),
            width,
            height,
            graveyard: self.graveyard.clone(),
        })))
    }

    /// Blade keeps every texture in the GENERAL layout. Moving there now, before
    /// OpenGL writes the first frame, keeps that frame from being discarded later.
    fn init_layout(&self, texture: gpu::Texture) {
        let mut encoder = self.gpu.create_command_encoder(gpu::CommandEncoderDesc {
            name: "video init",
            buffer_count: 1,
        });
        encoder.start();
        encoder.init_texture(texture);
        let sync_point = self.gpu.submit(&mut encoder);
        self.gpu.wait_for(&sync_point, 1000);
        self.gpu.destroy_command_encoder(&mut encoder);
    }
}

impl VideoTexture {
    /// Width in pixels.
    pub fn width(&self) -> u32 {
        self.0.width
    }

    /// Height in pixels.
    pub fn height(&self) -> u32 {
        self.0.height
    }

    /// The memory's fd, once: OpenGL takes ownership of it when the import works.
    pub fn take_fd(&self) -> Option<OwnedFd> {
        self.0.fd.lock().ok()?.take()
    }

    /// Size of the memory in bytes, for `glImportMemoryFdEXT`.
    pub fn memory_size(&self) -> u64 {
        self.0.exported.size
    }

    /// UUID of the GPU, to compare with OpenGL's `GL_DEVICE_UUID_EXT`.
    pub fn device_uuid(&self) -> [u8; 16] {
        self.0.exported.device_uuid
    }

    /// True while a clone exists elsewhere, for example in a scene being drawn.
    pub fn is_shared(&self) -> bool {
        Arc::strong_count(&self.0) > 1
    }

    /// True if both handles point at the same texture.
    pub fn same_as(&self, other: &VideoTexture) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    pub(crate) fn view(&self) -> gpu::TextureView {
        self.0.view
    }
}

impl std::fmt::Debug for VideoTexture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "VideoTexture({}x{})", self.0.width, self.0.height)
    }
}

impl Drop for Inner {
    fn drop(&mut self) {
        if let Ok(mut graves) = self.graveyard.lock() {
            graves.push((self.exported, self.view));
        }
    }
}
