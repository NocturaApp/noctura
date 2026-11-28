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
