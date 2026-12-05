# Notes for coding agents

Noctura is a cross-platform desktop app (Rust, GPUI 0.2; Windows, Linux and macOS)
that streams movies and series from torrents while they download. `PLAN.md` holds the design and the reasons behind it.

## Layout

- `crates/app` — the GPUI app (binary `noctura`). One small file per piece of UI or behaviour.
- `crates/torrent` — the torrent engine (librqbit) and the local HTTP stream mpv reads from.
- `crates/library` — watch history and resume points in SQLite.
- `crates/addons` — Stremio add-on client (Cinemeta, Torrentio, …).
- `crates/indexers` — search sources defined as JSON in `indexers/`.
- `crates/core` — rules with no screen code, shared with the Android app
  ([NocturaApp/noctura-android](https://github.com/NocturaApp/noctura-android), through git):
  source picking, Internet Archive readers, taste and home-row choices, skip-intro
  chapters, bundled subtitle add-ons, TMDB lookup. Change a rule here and both apps
  get it; `crates/app` re-exports the moved modules so its call sites stay the same.
- The home server lives in [NocturaApp/noctura-server](https://github.com/NocturaApp/noctura-server).
  It uses `noctura-library` and `noctura-torrent` from this repo through git; the
  `[patch]` in `Cargo.toml` points them back at `crates/` here.

## Commands

```sh
brew install mpv              # libmpv (macOS); libmpv-dev on Debian/Ubuntu
cargo run -p noctura
cargo test -p noctura -p noctura-core -p noctura-library -p noctura-torrent -p noctura-addons -p noctura-indexers
cargo fmt
```

## Code style (keep it simple)

- Code a person can read top to bottom. Small files and functions (about 50 lines).
- Every file starts with a short `//!` header: what it does and why.
- Plain loops and `match` instead of long iterator chains. No macros, generics,
  lifetimes or `dyn` unless they are really needed.
- Comments explain why, not what. Comments are written in Romanian.
- UI text is Romanian and goes through `tr("…")`; add the English pair to
  `crates/app/src/lang_en.rs`.
- Icons are single-colour SVG masks in `crates/app/assets/icons/`.
- Data lives in `~/Library/Application Support/Noctura` (`dirs::data_dir()`).

## Testing in the app

Development hooks read `NOCTURA_*` environment variables, for example
`NOCTURA_DETAILS=Nosferatu1922` opens a title's details on start and
`NOCTURA_SEARCH="buster keaton"` runs a search. Each hook's file (`noctura_dev*.rs`)
explains it. Use public-domain titles from Internet Archive when testing playback.

## Streaming

Before changing the engine, the race or the mpv setup, read `docs/STREAMING.md`.
It covers how to measure film start (`scripts/measure_start.py`), the librqbit
behaviour that caused the delays, and the patched librqbit in `patches/`.
