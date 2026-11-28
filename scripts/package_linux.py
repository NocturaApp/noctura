#!/usr/bin/env python3
"""Face pachetele de Linux din `target/release/noctura`, în `dist/`:

- `noctura-linux-x64.tar.gz`: folderul gata de rulat, pentru orice distribuție;
- `noctura_<versiune>_amd64.deb`: pentru Debian și Ubuntu, cu libmpv2 ca dependență,
  ca apt s-o aducă singur, și cu Noctura în meniul de aplicații;
- `Noctura-x86_64.AppImage`: un singur fișier care merge fără instalare; linuxdeploy
  copiază în el libmpv și bibliotecile lui, deci nu cere nimic în plus.

Aplicația își caută `assets/` și `indexers/` lângă executabil (`resources.rs`),
deci în fiecare pachet stau împreună. Rulează în CI (`.github/workflows/build.yml`),
pe Ubuntu, cu `dpkg-deb`, `rsvg-convert` și linuxdeploy (calea în LINUXDEPLOY).

Folosire, din rădăcina proiectului:  python3 scripts/package_linux.py
"""

import os
import shutil
import subprocess
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DIST = ROOT / "dist"
BINARY = ROOT / "target" / "release" / "noctura"
VERSION = tomllib.loads((ROOT / "crates/app/Cargo.toml").read_text())["package"]["version"]

DESKTOP = """[Desktop Entry]
Type=Application
Name=Noctura
Comment=Stream movies and series the moment you want them
Exec=noctura
Icon=noctura
Categories=AudioVideo;Video;Player;
Terminal=false
"""

CONTROL = f"""Package: noctura
Version: {VERSION}
Architecture: amd64
Maintainer: NocturaApp <https://github.com/NocturaApp/noctura>
Depends: libmpv2
Section: video
Priority: optional
Homepage: https://nocturaapp.github.io
Description: Stream anything, the moment you want it
 Works with Stremio add-ons and Internet Archive; mpv is the player.
"""


def run(*args, env=None):
    subprocess.run([str(a) for a in args], check=True, env=env)


def fresh(folder):
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir(parents=True)
    return folder


def put_app(folder):
    """Executabilul, cu `assets/`, `indexers/` și licența lângă el."""
    folder.mkdir(parents=True, exist_ok=True)
    shutil.copy2(BINARY, folder / "noctura")
    shutil.copytree(ROOT / "crates/app/assets", folder / "assets")
    shutil.copytree(ROOT / "indexers", folder / "indexers")
    shutil.copy2(ROOT / "LICENSE", folder / "LICENSE")


def icon_png(path):
    """Iconul la 256 px, din SVG, cu marginile lui (nu cel tăiat din aplicație)."""
    path.parent.mkdir(parents=True, exist_ok=True)
    run("rsvg-convert", "-w", "256", "-h", "256", ROOT / "scripts/icon/noctura.svg", "-o", path)


def tarball():
    pkg = fresh(DIST / "linux-tar")
    put_app(pkg / "noctura")
    shutil.copy2(ROOT / "README.md", pkg / "noctura")
    shutil.copy2(ROOT / "scripts/icon/noctura.svg", pkg / "noctura" / "noctura.svg")
    run("tar", "-czf", DIST / "noctura-linux-x64.tar.gz", "-C", pkg, "noctura")


def deb():
    """Aplicația în /usr/lib/noctura, cu `noctura` în PATH și în meniul de aplicații."""
    root = fresh(DIST / "linux-deb")
    put_app(root / "usr/lib/noctura")
    (root / "usr/bin").mkdir(parents=True)
    # Pe Linux, current_exe() urmează legătura, deci folderele se găsesc tot lângă ea.
    os.symlink("../lib/noctura/noctura", root / "usr/bin/noctura")
    (root / "usr/share/applications").mkdir(parents=True)
    (root / "usr/share/applications/noctura.desktop").write_text(DESKTOP)
    icon_png(root / "usr/share/icons/hicolor/256x256/apps/noctura.png")
    (root / "DEBIAN").mkdir()
    (root / "DEBIAN/control").write_text(CONTROL)
    run("dpkg-deb", "--build", "--root-owner-group", root, DIST / f"noctura_{VERSION}_amd64.deb")


def appimage():
    """linuxdeploy pune executabilul în usr/bin și îi adaugă bibliotecile."""
    appdir = fresh(DIST / "linux-appdir")
    put_app(appdir / "usr/bin")
    desktop = DIST / "noctura.desktop"
    desktop.write_text(DESKTOP)
    icon = DIST / "noctura.png"
    icon_png(icon)
    env = dict(os.environ, OUTPUT="Noctura-x86_64.AppImage")
    # Pe mașinile de CI nu e FUSE; linuxdeploy se despachetează și rulează așa.
    env["APPIMAGE_EXTRACT_AND_RUN"] = "1"
    linuxdeploy = os.environ.get("LINUXDEPLOY", "linuxdeploy")
    run(linuxdeploy, "--appdir", appdir, "--executable", appdir / "usr/bin/noctura",
        "--desktop-file", desktop, "--icon-file", icon, "--output", "appimage", env=env)
    shutil.move("Noctura-x86_64.AppImage", DIST / "Noctura-x86_64.AppImage")


def main():
    DIST.mkdir(exist_ok=True)
    tarball()
    deb()
    appimage()
    print("Gata:", ", ".join(p.name for p in sorted(DIST.glob("*")) if p.is_file()))


main()
