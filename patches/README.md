# Patched dependencies

- `xattr` 0.2.3 (pulled in by GPUI through `zed-async-tar`) asks libc for `ENOATTR`,
  which libc 0.2.191 no longer has on Linux. The copy here uses `ENODATA`, the same
  value, on Linux and Android. The rest is unchanged. Remove it once GPUI moves to
  xattr 1.x.
