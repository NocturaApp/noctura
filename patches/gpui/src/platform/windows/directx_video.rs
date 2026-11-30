//! Noctura patch: textures that the app draws video frames into with OpenGL and that
//! GPUI shows with `surface()`, so no frame passes through the CPU. Each texture is a
//! shared D3D11 texture: the app opens its handle on its own D3D11 device, on the same
//! adapter, and lets OpenGL draw into it through WGL_NV_DX_interop2.
//!
//! The two devices don't wait for each other on their own: without a lock GPUI read
//! half-written frames (one triangle of mpv's quad, or a black frame). So each texture
//! has a keyed mutex, used as a plain lock with key 0: the app holds it while OpenGL
//! writes a frame, GPUI while it draws one.

use std::sync::Arc;

use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::{IDXGIDevice, IDXGIKeyedMutex, IDXGIResource};
use windows::core::Interface;

/// Makes video textures for one window. Cheap to clone and usable from any thread.
#[derive(Clone)]
pub struct VideoTextures {
    device: ID3D11Device,
    luid: (u32, i32),
}

/// A texture to draw a video frame into. Clones share the same texture.
#[derive(Clone)]
pub struct VideoTexture(Arc<Inner>);

struct Inner {
    // Keeps the texture alive while the app or a scene uses it.
    _texture: ID3D11Texture2D,
    view: ID3D11ShaderResourceView,
    mutex: IDXGIKeyedMutex,
    device: ID3D11Device,
    handle: isize,
    width: u32,
    height: u32,
}

// SAFETY: the device isn't created single-threaded, so it may be used from any
// thread; the texture and view are only drawn on the window's thread.
unsafe impl Send for VideoTextures {}
unsafe impl Sync for VideoTextures {}
unsafe impl Send for Inner {}
unsafe impl Sync for Inner {}

impl VideoTextures {
    pub(crate) fn new(device: &ID3D11Device) -> Option<VideoTextures> {
        let dxgi: IDXGIDevice = device.cast().ok()?;
        let luid = unsafe { dxgi.GetAdapter().ok()?.GetDesc().ok()?.AdapterLuid };
        Some(VideoTextures {
            device: device.clone(),
            luid: (luid.LowPart, luid.HighPart),
        })
    }

    /// LUID of the adapter GPUI draws with (low and high part); the app makes its
    /// own D3D11 device on the same adapter.
    pub fn adapter_luid(&self) -> (u32, i32) {
        self.luid
    }

    /// An RGBA8 texture, or `None` if D3D11 can't make one.
    pub fn create(&self, width: u32, height: u32) -> Option<VideoTexture> {
        let desc = D3D11_TEXTURE2D_DESC {
            Width: width,
            Height: height,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_SHADER_RESOURCE.0 | D3D11_BIND_RENDER_TARGET.0) as u32,
            CPUAccessFlags: 0,
            MiscFlags: D3D11_RESOURCE_MISC_SHARED_KEYEDMUTEX.0 as u32,
        };
        let mut texture = None;
        let mut view = None;
        unsafe {
            self.device
                .CreateTexture2D(&desc, None, Some(&mut texture))
                .ok()?;
            let texture = texture?;
            self.device
                .CreateShaderResourceView(&texture, None, Some(&mut view))
                .ok()?;
            let handle = texture.cast::<IDXGIResource>().ok()?.GetSharedHandle().ok()?;
            let mutex = texture.cast::<IDXGIKeyedMutex>().ok()?;
            Some(VideoTexture(Arc::new(Inner {
                _texture: texture,
                view: view?,
                mutex,
                device: self.device.clone(),
                handle: handle.0 as isize,
                width,
                height,
            })))
        }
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

    /// The texture's shared handle, for `ID3D11Device::OpenSharedResource`.
    pub fn shared_handle(&self) -> isize {
        self.0.handle
    }

    /// True while a clone exists elsewhere, for example in a scene being drawn.
    pub fn is_shared(&self) -> bool {
        Arc::strong_count(&self.0) > 1
    }

    /// True if both handles point at the same texture.
    pub fn same_as(&self, other: &VideoTexture) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    /// The view to draw with, if the texture belongs to `device`. After a lost
    /// device GPUI draws with a new one, and old textures are skipped.
    pub(crate) fn view_for(&self, device: &ID3D11Device) -> Option<ID3D11ShaderResourceView> {
        (&self.0.device == device).then(|| self.0.view.clone())
    }

    /// Waits until the app has finished writing the frame. False after `timeout_ms`:
    /// skip the frame rather than freeze the window.
    pub(crate) fn lock(&self, timeout_ms: u32) -> bool {
        acquire_sync(&self.0.mutex, timeout_ms)
    }

    /// Lets the app write into the texture again once GPUI's draw is done.
    pub(crate) fn unlock(&self) {
        let _ = unsafe { self.0.mutex.ReleaseSync(0) };
    }
}

/// `AcquireSync` with key 0. Called through the vtable because the windows crate
/// turns `WAIT_TIMEOUT` (a success code) into `Ok`, and then we'd draw unlocked.
fn acquire_sync(mutex: &IDXGIKeyedMutex, timeout_ms: u32) -> bool {
    let acquire = Interface::vtable(mutex).AcquireSync;
    let result = unsafe { acquire(Interface::as_raw(mutex), 0, timeout_ms) };
    result.0 == 0
}

impl std::fmt::Debug for VideoTexture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "VideoTexture({}x{})", self.0.width, self.0.height)
    }
}
