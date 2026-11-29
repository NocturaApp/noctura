#[cfg(target_os = "macos")]
mod apple_compat;
mod blade_atlas;
mod blade_context;
mod blade_renderer;
// Noctura patch: video frames drawn by the app with OpenGL.
#[cfg(not(target_os = "macos"))]
mod blade_video;

#[cfg(target_os = "macos")]
pub(crate) use apple_compat::*;
pub(crate) use blade_atlas::*;
pub(crate) use blade_context::*;
pub(crate) use blade_renderer::*;
#[cfg(not(target_os = "macos"))]
pub(crate) use blade_video::Graveyard;
#[cfg(not(target_os = "macos"))]
pub use blade_video::{VideoTexture, VideoTextures};
