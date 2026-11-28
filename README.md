<p align="center"><img src="scripts/icon/noctura.svg" width="112" alt="Noctura icon"></p>

<h1 align="center">Noctura</h1>

<p align="center">Movies and series on Windows, Linux and macOS, playing while they download.</p>

<p align="center"><img src="docs/home.jpg" alt="Home"></p>

<p align="center">
  <img src="docs/details.jpg" width="49%" alt="Details window">
  <img src="docs/photos.jpg" width="49%" alt="Photos from Internet Archive">
</p>

## What it does

- Finds movies and series through Stremio add-ons and Internet Archive, and starts them in seconds.
- Keeps your traffic on a VPN or SOCKS5 proxy, with a kill switch.
- Remembers where you stopped, has profiles and learns what you like.
- Shares your library with every browser at home through [Noctura Server](https://github.com/NocturaApp/noctura-server).

A native app written in Rust with [GPUI](https://www.gpui.rs), with [mpv](https://mpv.io) as the player.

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
