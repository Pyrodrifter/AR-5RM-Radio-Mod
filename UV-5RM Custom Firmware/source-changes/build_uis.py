"""Build the AR-5RM firmware once per UI, with the screenshots the CPS shows for each.

  py source-changes/build_uis.py [--work C:/t/uis]

Writes "AR-5RM Firmware/AR-5RM_UI_<NAME>.BF", ui_shots.json for BaoForge, and
docs/screenshots/ui/<name>.png. The current UI has to come out as CURRENT, the build that
was checked; the others are the same firmware with other files from src/ui/looks.
Needs Rust 1.99.1, Python's Pillow, a short --work path on Windows, and BaoForge.html from
https://github.com/Pyrodrifter/Radio-Mod-CPS. Set BAOFORGE to it if that project isn't next to this one.
"""
import argparse
import base64
import hashlib
import json
import os
import random
import re
import struct
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from PIL import Image

import wrap_bf

HERE = Path(__file__).resolve().parent
SOURCE = HERE.parent / "firmware-source"
OUT = HERE.parent.parent / "AR-5RM Firmware"
# The CPS, for its themes. By default from a checkout next to this one.
BAOFORGE = Path(os.environ.get("BAOFORGE") or HERE.parents[2] / "Radio-Mod-CPS/BaoForge.html")
DOCS = HERE.parent.parent / "docs/screenshots/ui"
# The current UI as checked in the simulator on December 28, 2026. The one on a real radio since that day
# (aae7e87b) is the same without the faster squelch.
CURRENT = "917e0c064b81c4de8b7783991aff7ab1314f787a572443edd9b5ac7b642c8e7f"
FLAGS = "-C link-arg=-Tlink.x -C link-arg=--icf=all -C llvm-args=-enable-machine-outliner=always"
KEYS = ["bg", "card", "card_hi", "line", "text", "dim", "accent", "ok", "warn", "alert"]
# Colours some UIs make from two of the theme's, halfway between them. The CPS has the same list (uiPixels).
MIXES = [("text", "dim"), ("card", "card_hi"), ("dim", "accent")]
PAGES = {"home": "home{t}_single_rx", "vfo": "home{t}_single_vfo", "dual": "home{t}_dual_rx", "menu": "modes{t}"}
# The theme each UI had when it was new, for the pictures in docs.
OWN = {"original": "ORIGINAL RED", "rounded": "CLASSIC RED", "clean": "CLEAN BLUE", "current": "NIGHT OPS",
       "yetifeng": "YETIFENG", "kestrel": "KESTREL", "whisper": "DARK", "beacon": "HI CONTRAST", "cockpit": "COCKPIT",
       "halo": "HALO", "rescue": "RESCUE", "starship": "STARSHIP", "dotboard": "DOTBOARD", "mochi": "MOCHI",
       "nixie": "NIXIE", "stencil": "STENCIL", "topo": "TOPO", "duplex": "DUPLEX", "terminal": "TERMINAL",
       "poster": "POSTER", "metro": "METRO", "blueprint": "BLUEPRINT",
       "quartz": "QUARTZ", "carousel": "CAROUSEL", "quest": "QUEST", "boarding": "BOARDING", "outrun": "OUTRUN", "comic": "COMIC", "cassette": "CASSETTE", "dusk": "DUSK"}
# The home screens in src/ui/looks/faces, Pebble's too. Their letters have smooth edges, so they use many more mixes (see `smooth`).
FACES = ["rounded", *[*OWN][6:]]


def pack(rgb):
    r, g, b = rgb
    return (r >> 3) << 11 | (g >> 2) << 5 | b >> 3


def mix(a, b):
    """The firmware's `mix`."""
    return ((a >> 11) + (b >> 11)) // 2 << 11 | ((a >> 5 & 63) + (b >> 5 & 63)) // 2 << 5 | ((a & 31) + (b & 31)) // 2


# A dark theme whose ten colours, and the mixes of them, are all different and in no picture.
MARKER = [0x0841, 0x07E1, 0x17FF, 0x27E5, 0xF81F, 0x881B, 0x3FE9, 0x47F3, 0x57ED, 0x67F7]

# Four more, so that no two mixes are the same colour in all of them.
MORE_MARKERS = [[random.Random(f"{t} {i}").randrange(1 << 16) for i in range(len(KEYS))] for t in range(4)]


def palette(theme):
    """What each of a screenshot's first indexes stands for in a theme."""
    return theme + [mix(theme[KEYS.index(a)], theme[KEYS.index(b)]) for a, b in MIXES]


def blend(a, b, k):
    """The firmware's `blend`: k sixteenths of the way from a to b."""
    return sum(((a >> at & bits) * (16 - k) + (b >> at & bits) * k >> 4) << at for at, bits in ((11, 31), (5, 63), (0, 31)))


def theme_library():
    """The CPS's own themes, as RGB565."""
    page = BAOFORGE.read_text(encoding="utf-8")
    page = page.split("const THEME_LIBRARY = [")[1].split("\n];")[0]
    signals = {"ok": (92, 200, 96), "warn": (240, 180, 48), "alert": (232, 72, 56)}
    themes = {}
    for name, body in re.findall(r'\{ name: "([A-Z ]+)", colors: \{(.*?)\} \}', page, re.S):
        colors = {k: tuple(map(int, v.split(","))) for k, v in re.findall(r"(\w+): \[([\d, ]+)\]", body)}
        themes[name] = [pack({**signals, **colors}[k]) for k in KEYS]
    return themes


def theme_set(themes):
    return b"".join(struct.pack("<10H", *t) + b"\0" * 12 for t in themes) + b"THM1"


def run(args, cwd, env=None):
    done = subprocess.run(args, cwd=cwd, env={**os.environ, **(env or {})}, capture_output=True, text=True, encoding="utf-8", errors="replace")
    if done.returncode:
        raise SystemExit(f"{' '.join(map(str, args))}\n{(done.stdout + done.stderr)[-3000:]}")
    return done.stdout


def features(name, base=""):
    return ",".join(filter(None, [base, f"ui-{name}" if name != "current" else ""]))


def firmware(name, work):
    target = work / f"f-{name}"
    run(["cargo", "+1.99.1", "build", "--release", "--features", features(name, "ar5rm-nrf-bench-full-power"), "--target-dir", target],
        SOURCE, {"RUSTFLAGS": FLAGS, "CARGO_BUILD_JOBS": "4"})
    image = work / f"{name}.bin"
    # elf2bin checks the size; memory.x stops the build if the app arena moved.
    run([sys.executable, HERE / "elf2bin.py", target / "thumbv7em-none-eabi/release/bf5rh-fw", image], HERE)
    return wrap_bf.wrap(image.read_bytes())


def pixels(path):
    """A screenshot's 160x128 pixels as RGB565."""
    image = Image.open(path).convert("RGB").resize((160, 128), Image.Resampling.NEAREST)
    data = image.tobytes()
    return [pack(data[i:i + 3]) for i in range(0, len(data), 3)]


def screens(name, work):
    """Every page drawn in the marker theme, the UI's own colours and the light theme."""
    target = work / f"e-{name}"
    emulator = HERE / "emulator"
    host = re.search(r"host: (\S+)", run(["rustc", "-vV"], emulator)).group(1)
    args = ["cargo", "build", "--release", "--target", host, "--target-dir", target]
    run(args + (["--features", features(name)] if name != "current" else []), emulator, {"CARGO_BUILD_JOBS": "4", "RUSTFLAGS": ""})
    library = theme_library()
    sets = [[MARKER, library[OWN[name]], library["NIGHT RED"], library["LIGHT"]]] + ([MORE_MARKERS] if name in FACES else [])
    pages = {page: [] for page in PAGES}
    for n, four in enumerate(sets):
        themes, shots = work / f"{name}{n}.themes", work / f"s-{name}{n}"
        themes.write_bytes(theme_set(four))
        said = run([target / host / "release" / ("emu.exe" if os.name == "nt" else "emu"), "--ar5rm", "--themes", themes, "--run", f"uis-{name}{n}",
                    "--state", work / f"state-{name}{n}", "--screens", shots], emulator)
        print(said.splitlines()[0].strip(), f"({name})")
        for page, file in PAGES.items():
            pages[page] += [pixels(shots / (file.format(t=t) + ".bmp")) for t in range(4)]
    return pages


def colored(indexes, fixed, theme):
    """A screenshot in a theme, as the CPS colours it."""
    look = palette(theme)
    light = theme[0] >> 15
    return [look[i] if i < len(look) else look[0] if light else fixed[i - len(look)] for i in indexes]


def packed(indexes):
    runs = bytearray()
    for i in indexes:
        if runs and runs[-1] == i and runs[-2] < 255:
            runs[-2] += 1
        else:
            runs += bytes([1, i])
    return base64.b64encode(runs).decode("ascii")


def smooth(name, pages, themes):
    """`encode` for the faces: finds which mix of two theme colours each pixel is, by its colour in all the themes."""
    plain = {tuple(t[i] for t in themes): i for i in range(len(KEYS))}
    every = {tuple(blend(t[a], t[b], k) for t in themes): (KEYS[a], KEYS[b], k)
             for a in range(len(KEYS)) for b in range(a + 1, len(KEYS)) for k in range(2, 16, 2)}
    assert len(plain) == len(KEYS) and not plain.keys() & every.keys() and len(every) == 45 * 7
    mixes, out = [], {}
    for page, shots in pages.items():
        indexes = []
        for color in zip(*shots):
            if color not in plain:
                assert color in every, f"{name} {page}: {color} is no mix of two theme colors"
                plain[color] = len(KEYS) + len(mixes)
                mixes.append(every[color])
            indexes.append(plain[color])
        out[page] = packed(indexes)
    assert len(plain) < 256
    return {"fixed": [], "mixes": mixes, "pages": out}


def encode(name, pages):
    """Screenshots as runs of palette indexes, so the CPS can show them in any theme."""
    if name in FACES:
        library = theme_library()
        return smooth(name, pages, [MARKER, *(library[n] for n in (OWN[name], "NIGHT RED", "LIGHT")), *MORE_MARKERS])
    known = {c: i for i, c in enumerate(palette(MARKER))}
    assert len(known) == len(KEYS) + len(MIXES)
    library, fixed, out = theme_library(), [], {}
    for page, shots in pages.items():
        for color in shots[0]:
            if color not in known:
                known[color] = len(known)
                fixed.append(color)
        assert len(known) < 256
        indexes = [known[c] for c in shots[0]]
        for shot, theme in zip(shots[1:], [OWN[name], "NIGHT RED", "LIGHT"]):
            wrong = sum(a != b for a, b in zip(colored(indexes, fixed, library[theme]), shot))
            assert not wrong, f"{name} {page}: {wrong} pixels differ from the emulator in {theme}"
        out[page] = packed(indexes)
    return {"fixed": fixed, "pages": out}


def picture(name, pages):
    """The four pages side by side, in the UI's own colours."""
    sheet = Image.new("RGB", (4 * 320 + 3 * 16, 256), (32, 34, 36))
    for n, shots in enumerate(pages.values()):
        page = Image.new("RGB", (160, 128))
        page.putdata([(round((c >> 11) * 255 / 31), round((c >> 5 & 63) * 255 / 63), round((c & 31) * 255 / 31)) for c in shots[1]])
        sheet.paste(page.resize((320, 256), Image.Resampling.NEAREST), (n * 336, 0))
    sheet.save(DOCS / f"{name}.png", optimize=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--work", type=Path, default=Path("C:/t/uis"))
    work = parser.parse_args().work.resolve()
    work.mkdir(parents=True, exist_ok=True)
    DOCS.mkdir(parents=True, exist_ok=True)
    assert {*OWN.values(), "NIGHT RED", "LIGHT"} <= theme_library().keys()
    # The UIs may only change what is drawn: nothing outside src/ui may ask which one it is.
    for file in (SOURCE / "src").rglob("*.rs"):
        if (SOURCE / "src/ui") not in file.parents:
            assert '"ui-' not in file.read_text(encoding="utf-8"), f"{file} depends on the UI"
    with ThreadPoolExecutor(8) as pool:
        built = {name: pool.submit(firmware, name, work) for name in OWN}
        drawn = {name: pool.submit(screens, name, work) for name in OWN}
        built = {name: job.result() for name, job in built.items()}
        drawn = {name: job.result() for name, job in drawn.items()}
    assert hashlib.sha256(built["current"]).hexdigest() == CURRENT, "the current UI isn't the build that was checked any more"
    shots = {name: encode(name, pages) for name, pages in drawn.items()}
    for name, bf in built.items():
        picture(name, drawn[name])
        (OUT / f"AR-5RM_UI_{name.upper()}.BF").write_bytes(bf)
        print(f"{name}: {len(bf) - 16} bytes, {61440 + 16 - len(bf)} free")
    (HERE / "ui_shots.json").write_text(json.dumps(shots, indent=1) + "\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
