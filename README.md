<p align="center"><img src="scripts/icon/noctura.svg" width="112" alt="Noctura icon"></p>

<h1 align="center">Noctura</h1>

<p align="center"><b>Stream anything, the moment you want it.</b><br>Windows · Linux · macOS</p>

<p align="center"><img src="docs/home.jpg" alt="Home"></p>

<p align="center">
  <img src="docs/details.jpg" width="49%" alt="Details window">
  <img src="docs/photos.jpg" width="49%" alt="Photo gallery">
</p>

## What it does

- Works with Stremio add-ons: paste a link, and its catalogs, streams and subtitles show up.
- Finds movies and series through those add-ons and Internet Archive, and starts them in seconds.
- Works with your own VPN or SOCKS5 proxy: all its traffic goes through it, and an optional
  kill switch stops torrents if the VPN drops. Noctura doesn't provide a VPN or proxy.
- Remembers where you stopped, has profiles and learns what you like.
- Has a photo gallery in the spirit of Google Photos: albums, a fast grid and a full-screen viewer.
- Shares your library with every browser at home through [Noctura Server](https://github.com/NocturaApp/noctura-server).

A native app written in Rust with [GPUI](https://www.gpui.rs), with [mpv](https://mpv.io) as the player.

## Download

Get the package for your system from the [latest release](https://github.com/NocturaApp/noctura/releases/latest).
The packages aren't signed yet, so the first launch needs one extra step:

- **macOS** (Apple silicon): unzip, move Noctura to Applications and open it. When macOS refuses,
  go to System Settings → Privacy & Security and choose Open Anyway.
- **Windows**: unzip and run `noctura.exe`; if SmartScreen stops it, choose More info → Run anyway.
- **Linux**: the AppImage runs as it is (`chmod +x` first). The `.deb` is for Debian and Ubuntu;
  with the `.tar.gz`, install libmpv (`libmpv2`) and run `noctura/noctura`.

## Build

Noctura needs libmpv: `brew install mpv` on macOS, `libmpv-dev` on Debian and Ubuntu,
`libmpv-2.dll` on Windows. Then:

```sh
cargo run -p noctura
```

Development and testing happen on macOS first. `python3 scripts/package_mac.py` makes
`dist/Noctura.app`, which also runs on a Mac without Homebrew.

Noctura hosts no content. You are responsible for what you watch and share.

## License

[GPL-3.0-or-later](LICENSE)
