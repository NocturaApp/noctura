//! Bucățile de OpenGL ale fiecărui sistem, sub aceleași nume, ca randarea pe placa
//! video (`player_mpv_render_gl.rs`) să fie una singură. `Gl` e contextul, `Target`
//! un cadru în care desenează mpv, iar `VideoSurface` cadrul gata, pentru fereastră.

#[cfg(target_os = "macos")]
pub use crate::player_gl::{Gl, proc_address};
#[cfg(target_os = "macos")]
pub use crate::player_gl_target::{Target, VideoSurface};

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub use crate::player_gl_linux::{Gl, proc_address};
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub use crate::player_gl_linux_target::{Target, VideoSurface};

#[cfg(windows)]
pub use crate::player_gl_windows::{Gl, proc_address};
#[cfg(windows)]
pub use crate::player_gl_windows_target::{Target, VideoSurface};
