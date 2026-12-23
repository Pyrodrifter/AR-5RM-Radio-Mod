"""Writes tables.rs: the line-drawn letters, Halo's ring, Mochi's cat and Quartz's segments.   python make_tables.py   (needs Pillow)"""
import math
from pathlib import Path

from PIL import Image, ImageDraw

# Each letter is lines through points on a grid 5 wide and 7 high: "xy xy xy".
LETTERS = {
    "?": ["01 10 30 41 42 23 24", "26 26"],  # first: it stands in for what isn't here
    "A": ["06 02 20 42 46", "04 44"], "B": ["00 06", "00 30 41 42 33 03", "33 44 45 36 06"], "C": ["41 30 10 01 05 16 36 45"],
    "D": ["00 06", "00 30 41 45 36 06"], "E": ["40 00 06 46", "03 33"], "F": ["40 00 06", "03 33"], "G": ["41 30 10 01 05 16 36 45 43 23"],
    "H": ["00 06", "40 46", "03 43"], "I": ["10 30", "20 26", "16 36"], "J": ["40 45 36 16 05"], "K": ["00 06", "40 03 46"],
    "L": ["00 06 46"], "M": ["06 00 23 40 46"], "N": ["06 00 46 40"], "O": ["10 30 41 45 36 16 05 01 10"], "P": ["00 06", "00 30 41 42 33 03"],
    "Q": ["10 30 41 45 36 16 05 01 10", "24 46"], "R": ["00 06", "00 30 41 42 33 03", "23 46"], "S": ["41 30 10 01 02 13 33 44 45 36 16 05"],
    "T": ["00 40", "20 26"], "U": ["00 05 16 36 45 40"], "V": ["00 26 40"], "W": ["00 06 23 46 40"], "X": ["00 46", "40 06"],
    "Y": ["00 23 40", "23 26"], "Z": ["00 40 06 46"],
    "0": ["10 30 41 45 36 16 05 01 10"], "1": ["11 20 26", "16 36"], "2": ["01 10 30 41 42 06 46"], "3": ["01 10 30 41 42 33 44 45 36 16 05", "13 33"],
    "4": ["36 30 04 44"], "5": ["40 00 02 32 43 45 36 16 05"], "6": ["41 30 10 01 05 16 36 45 43 32 02"], "7": ["00 40 16"],
    "8": ["13 33 42 41 30 10 01 02 13 04 05 16 36 45 44 33"], "9": ["05 16 36 45 41 30 10 01 03 14 44"],
    "-": ["13 33"], "+": ["13 33", "22 24"], ".": ["26 26"], ":": ["22 22", "25 25"], "/": ["40 06"], "#": ["10 16", "30 36", "02 42", "04 44"],
    "*": ["21 25", "02 44", "42 04"], "&": ["46 11 20 31 04 05 16 26 44"], "_": ["06 46"], "'": ["20 22"], "!": ["20 24", "26 26"],
    "(": ["30 21 25 36"], ")": ["10 21 25 16"],
}
CAT_W, CAT_H = 32, 48
# The parts of a 14-segment digit: top a, bottom d, left f e, right b c, middle g h, centre i j, corners k l m n.
PARTS = "adfebcghijklmn"
SEGMENTS = {
    "?": "abhj", "A": "abcefgh", "B": "abcdhij", "C": "adef", "D": "abcdij", "E": "adefg", "F": "aefg", "G": "acdefh", "H": "bcefgh", "I": "adij",
    "J": "bcde", "K": "efgln", "L": "def", "M": "bcefkl", "N": "bcefkn", "O": "abcdef", "P": "abefgh", "Q": "abcdefn", "R": "abefghn", "S": "acdfgh",
    "T": "aij", "U": "bcdef", "V": "eflm", "W": "bcefmn", "X": "klmn", "Y": "jkl", "Z": "adlm",
    "0": "abcdef", "1": "bc", "2": "abdegh", "3": "abcdgh", "4": "bcfgh", "5": "acdfgh", "6": "acdefgh", "7": "abc", "8": "abcdefgh", "9": "abcdfgh",
    "-": "gh", "+": "ghij", ".": "", ":": "ij", "/": "lm", "#": "bcdghij", "*": "ghijklmn", "&": "adeghkn", "_": "d", "'": "i", "!": "ij", "(": "ln", ")": "km",
}


def strokes():
    """A byte a point: x + 5 y, plus 64 on a line's last and 128 on a letter's last."""
    out = []
    for lines in LETTERS.values():
        letter = []
        for line in lines:
            letter += [int(p[0]) + 5 * int(p[1]) for p in line.split()]
            letter[-1] |= 64
        letter[-1] |= 128
        assert len(letter) <= 20
        out += letter
    return out


def cat():
    """The left half of the cat, 2 bits a pixel: background, fur, outline, pink."""
    k, s, cx, cy = 9, .8, 32, 28
    colors = [(0, 0, 0), (1, 1, 1), (2, 2, 2), (3, 3, 3)]
    _, fur, ink, pink = colors
    im = Image.new("RGB", (64 * k, CAT_H * k))
    d = ImageDraw.Draw(im)

    def p(x, y):
        return (cx + x * s) * k, (cy + y * s) * k

    def oval(x0, y0, x1, y1, color):
        d.ellipse((*p(x0, y0), *p(x1, y1)), fill=color)

    ear = [(-35, -4), (-33, -34), (-7, -23)]
    d.polygon([p(*q) for q in ear], fill=ink)
    d.polygon([p(*q) for q in [(-32.5, -8), (-31, -30), (-10, -21)]], fill=fur)
    d.polygon([p(*q) for q in [(-29, -14), (-28, -26), (-17, -21)]], fill=pink)
    oval(-38, -26, 38, 24, ink)
    oval(-36.2, -24.2, 36.2, 22.2, fur)
    for y in (4, 10):
        d.line((*p(-32, y), *p(-40, y + (y - 7) * .5)), fill=ink, width=k)
    small = [im.getpixel((x * k + k // 2, y * k + k // 2))[0] for y in range(CAT_H) for x in range(CAT_W)]
    return [sum(small[i + j] << 2 * j for j in range(4)) for i in range(0, len(small), 4)]


def table(name, kind, values):
    rows = [", ".join(map(str, values[i:i + 24])) for i in range(0, len(values), 24)]
    return f"const {name}: [{kind}; {len(values)}] = [\n    " + ",\n    ".join(rows) + ",\n];\n"


if __name__ == "__main__":
    angles = [math.radians(135 + 9 * k) for k in range(31)]
    ring = [f"({round(100 * math.cos(a))}, {round(100 * math.sin(a))})" for a in angles]
    text = "// Made by make_tables.py.\n\n" + table("CHARS", "u8", [ord(c) for c in LETTERS]) + table("STROKES", "u8", strokes())
    text += '#[cfg(feature = "ui-halo")]\n' + table("RING", "(i8, i8)", ring) + '#[cfg(feature = "ui-mochi")]\n' + table("CAT", "u8", cat())
    segments = [sum(1 << PARTS.index(p) for p in SEGMENTS[c]) for c in LETTERS]
    text += '#[cfg(feature = "ui-quartz")]\n' + table("SEGMENTS", "u16", segments)
    Path(__file__).with_name("tables.rs").write_text(text, encoding="utf-8", newline="\n")
