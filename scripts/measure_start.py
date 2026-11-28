# Măsoară cât durează pornirea unui film din torrent, fără aplicație: pornește
# exemplul `stream` al motorului cu un HOME nou (deci cache gol), apoi mpv pe
# adresa locală, și scrie după câte secunde apare adresa și după câte începe redarea.
# Așa se compară două variante ale motorului pe același torrent (vezi docs/STREAMING.md).
#
#   cargo build -p noctura-torrent --example stream
#   python3 scripts/measure_start.py <folder gol pentru HOME> "<magnet>" [interfață VPN]
#
# Fiecare rulare are nevoie de alt folder, altfel filmul e deja în cache.

import os
import subprocess
import sys
import time

STREAM = "target/debug/examples/stream"


def main():
    home, magnet = sys.argv[1], sys.argv[2]
    env = dict(os.environ, HOME=home)
    if len(sys.argv) > 3:
        env["NOCTURA_INTERFACE"] = sys.argv[3]
    os.makedirs(home, exist_ok=True)
    started = time.time()
    engine = subprocess.Popen([STREAM, magnet], env=env, stdout=subprocess.PIPE, text=True)
    try:
        url = engine.stdout.readline().strip()
        print(f"adresa după {time.time() - started:.2f} s: {url}")
        print(f"redarea după încă {first_frame(url):.2f} s")
    finally:
        engine.kill()


def first_frame(url):
    """Secundele până când mpv scrie PLAYING, adică a început redarea."""
    started = time.time()
    mpv = subprocess.Popen(
        ["mpv", "--no-config", "--vo=null", "--ao=null", "--sub-auto=no", "--end=1",
         "--term-playing-msg=PLAYING", url],
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    for line in mpv.stdout:
        if "PLAYING" in line:
            break
    mpv.kill()
    return time.time() - started


main()
