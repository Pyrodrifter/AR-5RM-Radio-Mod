"""Small pixel art helpers for make_animations.py and make_pictures.py. Needs numpy and Pillow."""
import numpy as np

BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16 + 1 / 32

NAME = "AR-5RM"
# Its letters, two pixels thick.
LOGO = {
    "A": ["..###..", ".#####.", "##...##", "##...##", "##...##", "#######", "#######"] + ["##...##"] * 4,
    "-": ["....."] * 5 + ["#####", "#####"] + ["....."] * 4,
    "5": ["#######", "#######", "##.....", "##.....", "######.", "#######", ".....##", ".....##", "##...##", "#######", ".#####."],
    "M": ["##.....##", "###...###", "####.####", "#########", "##.###.##", "##..#..##"] + ["##.....##"] * 5,
    "R": ["######.", "#######", "##...##", "##...##", "#######", "######.", "##.##..", "##..##.", "##..##.", "##...##", "##...##"],
}
# The usual 5x7 letters, a column a byte, top row in bit 0.
SMALL = {k: bytes.fromhex(v) for k, v in {
    "A": "7E1111117E", "B": "7F49494936", "C": "3E41414122", "D": "7F4141221C", "E": "7F49494941", "F": "7F09090901", "G": "3E4149497A",
    "H": "7F0808087F", "I": "00417F4100", "K": "7F08142241", "L": "7F40404040", "M": "7F020C027F", "N": "7F0408107F", "O": "3E4141413E",
    "P": "7F09090906", "R": "7F09192946", "S": "4649494931", "T": "01017F0101", "U": "3F4040403F", "V": "1F2040201F", "W": "3F4038403F",
    "X": "6314081463", "Y": "0708700807", "Z": "6151494543", "0": "3E5149453E", "1": "00427F4000", "2": "4261514946", "3": "2141454B31",
    "4": "1814127F10", "5": "2745454539", "6": "3C4A494930", "7": "0171090503", "8": "3649494936", "9": "064949291E", "-": "0808080808",
    ".": "0060600000", ">": "0041221408", ":": "0036360000", " ": "0000000000"}.items()}


def rgb565(color):
    """The nearest color the screen has, as 8-bit RGB."""
    r, g, b = (round(color[0] * 31 / 255), round(color[1] * 63 / 255), round(color[2] * 31 / 255))
    return (r << 3 | r >> 2, g << 2 | g >> 4, b << 3 | b >> 2)


class Art:
    """A grid of color names. Drawing outside it does nothing."""

    def __init__(self, width, height, palette, fill):
        self.w, self.h = width, height
        self.names = list(palette)
        self.index = {n: i for i, n in enumerate(self.names)}
        self.colors = np.array([rgb565(palette[n]) for n in self.names], np.uint8)
        self.a = np.full((height, width), self.index[fill], np.uint8)
        self.y, self.x = np.mgrid[0:height, 0:width]

    def copy(self):
        other = object.__new__(Art)
        other.__dict__ = {**self.__dict__, "a": self.a.copy()}
        return other

    def put(self, x, y, c):
        x, y = int(round(x)), int(round(y))
        if 0 <= x < self.w and 0 <= y < self.h:
            self.a[y, x] = self.index[c]

    def get(self, x, y):
        return self.names[self.a[int(y), int(x)]]

    def fill(self, mask, c):
        self.a[mask] = self.index[c]

    def rect(self, x0, y0, x1, y1, c):
        self.fill((self.x >= x0) & (self.x <= x1) & (self.y >= y0) & (self.y <= y1), c)

    def disc(self, x, y, r, c, only=None):
        mask = (self.x - x) ** 2 + (self.y - y) ** 2 <= r * r
        self.fill(mask if only is None else mask & only, c)

    def line(self, x0, y0, x1, y1, c):
        n = int(max(abs(x1 - x0), abs(y1 - y0), 1))
        for i in range(n + 1):
            self.put(x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n, c)

    def dither(self, level):
        """Where a value from 0 to 1 shows as a pixel."""
        return level > np.tile(BAYER, (self.h // 4 + 1, self.w // 4 + 1))[: self.h, : self.w]

    def ramp(self, value, colors, where=None):
        """value 0 to 1 becomes one of the colors, mixed in a pattern in between."""
        v = np.clip(value, 0, 1) * (len(colors) - 1)
        low = np.minimum(v.astype(int), len(colors) - 1)
        pick = np.minimum(low + self.dither(v - low), len(colors) - 1)
        out = np.array([self.index[c] for c in colors], np.uint8)[pick]
        self.a = out if where is None else np.where(where, out, self.a)

    def sprite(self, rows, x, y, key, flip=False, below=None):
        for j, row in enumerate(rows):
            for i, ch in enumerate(reversed(row) if flip else row):
                if ch in key and (below is None or y + j >= below):
                    self.put(x + i, y + j, key[ch])

    def logo(self, x, y, top, bottom, shadow=None, size=1, gap=2, letters=6, move=None, below=None, colors=None):
        """The radio's name. move(i) shifts a letter; colors(i) gives a letter its own (top, bottom)."""
        for layer in ("shadow", "face"):
            if layer == "shadow" and not shadow:
                continue
            at = x
            for i, ch in enumerate(NAME):
                dy = move(i) if move else 0
                pair = colors(i) if colors else (top, bottom)
                if i < letters and dy is not None and pair:
                    for j, row in enumerate(LOGO[ch]):
                        for k, on in enumerate(row):
                            if on != "#":
                                continue
                            for v in range(size):
                                for u in range(size):
                                    px, py = at + k * size + u, y + j * size + v + dy
                                    if below is None or py >= below:
                                        if layer == "shadow":
                                            self.put(px + size, py + size, shadow)
                                        else:
                                            self.put(px, py, pair[0] if j < 5 else pair[1])
                at += (len(LOGO[ch][0]) + gap) * size

    def text(self, x, y, s, c, size=1):
        for ch in s:
            for i, col in enumerate(SMALL[ch]):
                for j in range(7):
                    if col >> j & 1:
                        self.rect(x + i * size, y + j * size, x + i * size + size - 1, y + j * size + size - 1, c)
            x += 6 * size

    def rgb(self):
        return self.colors[self.a]


LOGO_WIDTH = sum(len(LOGO[c][0]) for c in NAME) + 2 * 5   # with the usual gap
