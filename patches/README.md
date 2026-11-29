# Patched dependencies

- `xattr` 0.2.3 (pulled in by GPUI through `zed-async-tar`) asks libc for `ENOATTR`,
  which libc 0.2.191 no longer has on Linux. The copy here uses `ENODATA`, the same
  value, on Linux and Android. The rest is unchanged. Remove it once GPUI moves to
  xattr 1.x.
- `librqbit` 9.1.0 (the torrent engine) gives a slow peer the piece a player is
  waiting for and lets it keep that piece for seconds: its steal rule takes the oldest
  piece of all, and only after the streamed pieces were already handed out. Opening
  Sintel, the 600 KB MP4 index at the end of the file often took 4–6 s while the
  rest came at 8–15 MiB/s. The copy here changes only `acquire_piece` and adds
  `try_steal_urgent` in `src/piece_tracker.rs` (marked "Noctura patch"): free
  streamed pieces are reserved first, and one of the next 8 streamed pieces moves to
  a peer that is twice as fast. The median time to the first frame on a fresh
  Sintel went from about 5 s to about 3 s. Remove it once librqbit picks pieces for
  streams this way itself.
  The same copy also adds `src/bitv_folder.rs` and the `bitv_folder` session
  option. Upstream, fastresume (remembering which pieces a torrent has) works only
  with full session persistence, which Noctura doesn't use. Without it, the first
  Play of each cached film after an app start re-hashed the whole file: 13 GB on a
  USB disk took about 2 minutes, and a 1.4 GB file took 18 s versus 2 s with it.
  Remove it once librqbit offers fastresume without persistence.
- `gpui` 0.2.2 (the UI toolkit), without its examples. On macOS the film is drawn by
  mpv through OpenGL into an IOSurface-backed `CVPixelBuffer` and shown with
  `gpui::surface`, so no frame passes through the CPU. Upstream, the Metal renderer
  only accepts YCbCr 4:2:0 pixel buffers and asserts otherwise. The copy here
  (marked "Noctura patch") also accepts `kCVPixelFormatType_32BGRA`: a second
  pipeline in `src/platform/mac/metal_renderer.rs` and the `surface_bgra_fragment`
  shader in `shaders.metal`. With a 1440×836 window on a Retina Mac, CPU use while
  playing went from about 54% to 17% at 1080p and from about 91% to 20% at 4K HDR.
  Remove it once GPUI draws BGRA surfaces itself.
