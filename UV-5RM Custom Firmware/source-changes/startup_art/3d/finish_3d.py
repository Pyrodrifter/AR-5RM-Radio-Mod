"""Turn the renders of scenes.py into the startup pictures and animations the radios show.

  python finish_3d.py RENDERS OUT [name ...]     RENDERS holds a folder like orbit-UV-21R for each scene and radio

Pictures become PNGs the size of the screen, dithered to its 65,536 colors. Animations become GIFs of half that size,
64 frames of up to 16 colors, which is what the radio plays (it doubles the pixels). The names are drawn here, on
whole pixels, so they stay sharp. Needs numpy, Pillow and the fonts that come with Windows.
"""
import math
import random
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

from pixel import BAYER, Art, logo_width, rgb565

RADIOS = {"UV-21R": (128, 160), "AR-5RM": (160, 128)}
FRAMES, FRAME_MS, K = 64, 60, 4
RENDERS = OUT = None


def load(name, radio, f=0):
    """(colors, cover) as floats, colors not multiplied by cover."""
    a = np.asarray(Image.open(RENDERS / f"{name}-{radio}" / f"{f:03}.png").convert("RGBA"), float) / 255
    return a[..., :3], a[..., 3]


def shrink(color, cover, n):
    h, w = cover.shape
    box = lambda v: v.reshape(h // n, n, w // n, n, -1).mean((1, 3))
    a = box(cover[..., None])[..., 0]
    return box(color * cover[..., None]) / np.maximum(a, 1e-6)[..., None], a


def gradient(w, h, stops):
    y = (np.arange(h) + .5) / h
    return np.repeat(np.stack([np.interp(y, [p for p, _ in stops], [c[i] / 255 for _, c in stops]) for i in range(3)], -1)[:, None], w, 1)


# ---------------------------------------------------------------- pictures
def font(name, size):
    return ImageFont.truetype("C:/Windows/Fonts/" + name, size)


def words(im, x, y, s, size, fill, face="bahnschrift.ttf", track=0, halo=None):
    """Centered on x, y. fill is a color, or two for top and bottom. halo: (color, blur, times)."""
    f = font(face, size)
    wide = sum(f.getlength(c) + track for c in s) - track
    m = Image.new("L", im.size)
    d, at = ImageDraw.Draw(m), x - wide / 2
    for c in s:
        d.text((round(at), y), c, font=f, fill=255, anchor="lm")
        at += f.getlength(c) + track
    if halo:
        soft = np.asarray(m.filter(ImageFilter.MaxFilter(3)).filter(ImageFilter.GaussianBlur(halo[1])), float) * halo[2]
        im.paste(halo[0], (0, 0), Image.fromarray(np.clip(soft, 0, 255).astype(np.uint8)))
    if isinstance(fill[0], tuple):
        half = size * .36
        t = np.clip((np.arange(im.height) - y + half) / (2 * half), 0, 1)[:, None, None]
        ink = np.array(fill[0]) * (1 - t) + np.array(fill[1]) * t
        im.paste(Image.fromarray(np.repeat(ink, im.width, 1).astype(np.uint8)), (0, 0), m)
    else:
        im.paste(fill, (0, 0), m)


def sky_stars(bg, seed, n, bottom):
    rnd, (h, w, _) = random.Random(seed), bg.shape
    for _ in range(n):
        x, y, v, r = rnd.randrange(w), rnd.randrange(int(h * bottom)), rnd.uniform(.4, 1), rnd.choice((2, 2, 3, 4))
        bg[y:y + r, x:x + r] = np.maximum(bg[y:y + r, x:x + r], np.array((1, .96, .92)) * v)


def disc(bg, x, y, r, color, soft=1.5, power=1.0):
    h, w, _ = bg.shape
    yy, xx = np.mgrid[0:h, 0:w]
    a = np.clip((r - np.hypot(xx - x * w, yy - y * h)) / soft + .5, 0, 1)[..., None] * power
    bg[:] = bg * (1 - a) + np.array(color) / 255 * a


def halo(bg, x, y, r, color, power):
    h, w, _ = bg.shape
    yy, xx = np.mgrid[0:h, 0:w]
    a = np.exp(-((xx - x * w) ** 2 + (yy - y * h) ** 2) / (r * r))[..., None] * power
    bg[:] = 1 - (1 - bg) * (1 - np.array(color) / 255 * a)


NIGHT = [(0, (12, 14, 38)), (1, (44, 32, 78))]


def back(name, w, h, tall):
    if name == "handheld":
        bg = gradient(w, h, [(0, (6, 10, 26)), (.7, (20, 30, 64)), (1, (12, 14, 32))])
        halo(bg, .45 if tall else .28, .42, w * .42 if tall else w * .3, (54, 74, 170), .6)
    elif name == "sky-island":
        bg = gradient(w, h, [(0, (62, 92, 196)), (.5, (150, 146, 224)), (.85, (255, 190, 186)), (1, (255, 212, 170))])
        disc(bg, .2 if tall else .14, .3 if tall else .68, w * .085, (255, 246, 214))
        halo(bg, .2 if tall else .14, .3 if tall else .68, w * .2, (255, 226, 190), .5)
    elif name == "vacuum-tubes":
        bg = gradient(w, h, [(0, (14, 10, 26)), (.7, (52, 24, 40)), (1, (30, 14, 24))])
        halo(bg, .5, .5, w * .42, (255, 110, 40), .34)
    elif name == "dish-array":
        bg = gradient(w, h, [(0, (20, 16, 62)), (.3, (76, 36, 116)), (.52, (226, 84, 116)), (.66, (255, 178, 104))])
        sky_stars(bg, 5, 70, .3)
    elif name == "rover":
        bg = gradient(w, h, [(0, (56, 30, 62)), (.25, (176, 92, 86)), (.45, (250, 186, 136))])
        sky_stars(bg, 2, 24, .12)
        disc(bg, .92, .07 if tall else .26, w * .018, (150, 200, 255))
    elif name == "table-radio":
        bg = gradient(w, h, [(0, (48, 26, 84)), (.75, (150, 62, 122))])
        yy, xx = np.mgrid[0:h, 0:w]                           # wallpaper
        bg[((xx // (w // 16)) % 2 == 0)] *= .88
        halo(bg, .5, .42, w * .4, (255, 150, 90), .3)
    elif name in ("meadow", "eco-city"):
        bg = gradient(w, h, [(0, (10, 104, 214)), (.35, (74, 178, 246)), (.62, (206, 242, 255))])
        halo(bg, .1, .02, w * .3, (255, 255, 255), .85)
        yy, xx = np.mgrid[0:h, 0:w]                           # the ribbons of light in every wallpaper of the time
        for q, (a, b, c) in enumerate(((.42, .10, 1.3), (.47, .12, 1.1), (.36, .08, 1.7))):
            mid = h * (a + b * np.sin(xx / w * 3 * c + q)) - xx * .12
            bg += (np.exp(-((yy - mid) / (h * .012)) ** 2) * .22 + ((yy > mid) & (yy < mid + h * .09)) * (.12 * (1 - (yy - mid) / (h * .09))))[..., None]
    elif name == "arcade-cabinet":
        bg = gradient(w, h, [(0, (18, 8, 48)), (.8, (74, 22, 110)), (1, (40, 12, 70))])
        cx = .5 if tall else .7
        halo(bg, cx, .5, w * .5 if tall else w * .34, (255, 50, 170), .5)
        halo(bg, cx, .3, w * .3 if tall else w * .2, (70, 170, 255), .45)
    elif name == "lava-lamps":
        bg = gradient(w, h, [(0, (52, 14, 80)), (.85, (150, 40, 110))])
        yy, xx = np.mgrid[0:h, 0:w]                           # the wallpaper that went with them
        cell = w // (4 if tall else 6)
        ring = np.hypot((xx % cell) - cell / 2, (yy % cell) - cell / 2) / cell
        bg[(ring < .46) & (ring > .34)] *= .8
        bg[ring < .2] *= .86
    else:
        bg = gradient(w, h, [(0, (150, 240, 255)), (.25, (36, 184, 240)), (.8, (8, 92, 190)), (1, (6, 70, 160))])
        yy, xx = np.mgrid[0:h, 0:w]                           # light from above
        for x, s, wide in ((.1, .25, .05), (.32, .12, .08), (.58, -.05, .05), (.8, -.2, .09)):
            off = np.abs(xx / w - x - s * yy / h) / (wide * (1 + 1.4 * yy / h))
            bg += (np.clip(1 - off, 0, 1) * .3 * np.clip(1 - yy / h * 1.05, 0, 1))[..., None]
    return np.clip(bg, 0, 1)


def name_on(name, im, radio, tall):
    cx = im.width // 2
    small = "RADIO MOD"
    if name == "handheld":
        if tall:
            words(im, 64, 137, radio, 29, ((255, 246, 226), (255, 184, 72)), track=1, halo=((6, 8, 20), 3, 2.4))
            words(im, 64, 153, small, 10, (150, 190, 236), track=3, halo=((6, 8, 20), 2, 2))
        else:
            words(im, 112, 55, radio, 24, ((255, 246, 226), (255, 184, 72)))
            words(im, 112, 72, small, 10, (150, 190, 236), track=2)
    elif name == "sky-island":
        if tall:
            words(im, 64, 144, radio, 30, (255, 255, 255), track=1, halo=((92, 60, 130), 2, 1.6))
        else:
            words(im, 50, 20, radio, 24, (255, 255, 255), halo=((70, 60, 150), 2, 1.4))
            words(im, 50, 36, small, 10, (255, 236, 200), track=2, halo=((70, 60, 150), 2, 1))
    elif name == "vacuum-tubes":
        words(im, cx, 20 if tall else 17, radio, 30, ((255, 238, 190), (255, 138, 44)), track=1, halo=((226, 74, 20), 4, 1.1))
        if tall:
            words(im, cx, 143, small, 11, (236, 170, 120), track=3)
    elif name == "dish-array":
        words(im, cx if tall else 108, 22 if tall else 21, radio, 30 if tall else 26, ((255, 255, 255), (255, 206, 176)), track=1 if tall else 0, halo=((40, 20, 90), 3, 1))
        if tall:
            words(im, cx, 42, small, 10, (255, 190, 170), track=3)
    elif name == "rover":
        words(im, cx, 28 if tall else 18, radio, 30 if tall else 28, (255, 250, 238), track=1, halo=((110, 40, 44), 2.5, 1.5))
    elif name == "table-radio":
        words(im, cx if tall else 66, 25 if tall else 19, radio, 30 if tall else 27, ((255, 244, 206), (255, 190, 90)), track=1, halo=((60, 20, 70), 2.5, 1.5))
        if tall:
            words(im, cx, 146, small, 11, (255, 200, 130), track=3)
    elif name == "eco-city":
        words(im, cx, 144 if tall else 113, radio, 29 if tall else 25, (255, 255, 255), "segoeuib.ttf", halo=((20, 100, 20), 2.5, 1.8))
    elif name == "arcade-cabinet":
        if tall:
            words(im, cx, 15, radio, 27, ((255, 255, 255), (120, 240, 255)), track=1, halo=((255, 30, 160), 3.5, 1.5))
        else:
            words(im, 43, 44, radio, 21, ((255, 255, 255), (120, 240, 255)), halo=((255, 30, 160), 3.5, 1.5))
            words(im, 43, 60, small, 10, (255, 214, 60), track=2, halo=((60, 10, 90), 2, 1))
    elif name == "submarine":
        words(im, cx, 143 if tall else 114, radio, 31 if tall else 27, ((255, 255, 255), (255, 222, 70)), track=1, halo=((6, 30, 90), 2.5, 1.9))
    elif name == "lava-lamps":
        words(im, cx, 17 if tall else 13, radio, 30 if tall else 23, ((255, 244, 180), (255, 140, 60)), "ariblk.ttf", halo=((90, 0, 80), 3, 1.6))
    elif name == "meadow":
        words(im, cx, 32 if tall else 20, radio, 32 if tall else 30, (255, 255, 255), "segoeuib.ttf", halo=((0, 76, 176), 2.5, 1.7))
    else:
        words(im, cx, 24 if tall else 17, radio, 32 if tall else 28, (255, 255, 255), "segoeuib.ttf", halo=((0, 82, 170), 2.5, 1.7))


def picture(name, radio):
    w, h = RADIOS[radio]
    tall = h > w
    color, cover = load(name, radio)
    bg = back(name, w * K, h * K, tall)
    im = color * cover[..., None] + bg * (1 - cover[..., None])
    bright = np.clip(im.max(-1, keepdims=True) - .82, 0, 1) * 3 * im * cover[..., None]      # what shines, glows
    if name not in ("sky-island", "meadow", "aquarium", "rover", "eco-city", "submarine"):
        glow = Image.fromarray((np.clip(bright, 0, 1) * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(4 * K))
        im = 1 - (1 - np.clip(im, 0, 1)) * (1 - np.asarray(glow, float) / 255 * .8)
    im = Image.fromarray((np.clip(im, 0, 1) * 255).astype(np.uint8)).resize((w, h), Image.LANCZOS)
    name_on(name, im, radio, tall)
    a = np.asarray(im, float)                                 # the screen's colors, dithered
    t = np.tile(BAYER, (h // 4 + 1, w // 4 + 1))[:h, :w, None]
    top = np.array([31, 63, 31])
    v = np.minimum(top, np.where(a > 10, np.floor(a * top / 255 + t), np.round(a * top / 255))).astype(int)
    out = np.stack([v[..., 0] << 3 | v[..., 0] >> 2, v[..., 1] << 2 | v[..., 1] >> 4, v[..., 2] << 3 | v[..., 2] >> 2], -1).astype(np.uint8)
    return Image.fromarray(out)


# ---------------------------------------------------------------- animations
def pick(samples, k, seed=1):
    """The k colors that stand for these best."""
    rnd = np.random.default_rng(seed)
    s = samples[rnd.choice(len(samples), min(len(samples), 24000), False)]
    c = [s[rnd.integers(len(s))]]
    d = ((s - c[0]) ** 2).sum(-1)
    for _ in range(k - 1):                                    # start far apart, so small bright things get a color too
        c.append(s[rnd.choice(len(s), p=d ** 1.0 / d.sum())])
        d = np.minimum(d, ((s - c[-1]) ** 2).sum(-1))
    c = np.array(c)
    for _ in range(24):
        near = ((s[:, None] - c[None]) ** 2).sum(-1).argmin(1)
        c = np.array([s[near == i].mean(0) if (near == i).any() else c[i] for i in range(k)])
    return c


def with_these(samples, k, *fixed):
    """k colors: the ones that matter, then the best for the rest."""
    fixed = np.array(fixed, float) / 255
    far = ((samples[:, None] - fixed[None]) ** 2).sum(-1).min(1) > .012
    return np.concatenate([fixed, pick(samples[far], k - len(fixed))])


def nearest(color, palette, dither=0):
    h, w, _ = color.shape
    t = np.tile(BAYER, (h // 4 + 1, w // 4 + 1))[:h, :w, None] - .5
    return ((color[:, :, None] + t[..., None] * dither - palette[None, None]) ** 2).sum(-1).argmin(-1)


def model_frames(name, radio, frames=range(FRAMES)):
    return {f: shrink(*load(name, radio, f), K) for f in frames}


def with_colors(palette, found):
    return {**palette, **{f"m{i}": tuple(c * 255) for i, c in enumerate(found)}}


def lay(a, model, found, only=None):
    """Draws the model on the art."""
    color, cover = model
    index = np.array([a.index[f"m{i}"] for i in range(len(found))], np.uint8)[nearest(color, found, .05)]
    mask = cover > .5 if only is None else (cover > .5) & only
    a.a = np.where(mask, index, a.a)


def twinkle(a, seed, n, bottom, names, f, keep=lambda x, y: True):
    rnd = random.Random(seed)
    for _ in range(n):
        x, y, phase, bright = rnd.randrange(a.w), rnd.randrange(bottom), rnd.randrange(24), rnd.random()
        if keep(x, y):
            a.put(x, y, names[0] if bright > .5 and (f + phase) % 24 > 3 else names[1])


def drop(f, start, step=2, height=30):
    """Letters fall in one after another and bounce once."""
    def move(i):
        t = f - start - i * step
        if t < 0:
            return None
        return [-height, -height * 5 // 8, -height // 4, 0, -3, -4, -3, 0][t] if t < 8 else 0
    return move


def blocks(radio, w, h):
    models = model_frames("blocks", radio)
    found = pick(np.concatenate([c[a > .5] for c, a in models.values()]), 11)
    pal = with_colors(dict(n0=(6, 8, 24), n1=(14, 20, 54), n2=(30, 38, 92), n3=(58, 62, 140), white=(255, 250, 240)), found)
    floor = h // 2 + 8
    out = []
    for f in range(FRAMES):
        a = Art(w, h, pal, "n0")
        a.ramp(np.clip(a.y / floor, 0, 1) ** 2.2 * .92, ["n0", "n1", "n2"], a.y < floor)
        a.ramp(1 - np.clip((a.y - floor) / (h - floor), 0, 1) ** .7, ["n0", "n1", "n2"], a.y >= floor)
        a.rect(0, floor, w, floor, "n3")
        twinkle(a, 3, 60, floor - 8, ("white", "n3"), f)
        color, cover = models[f]
        mirror = np.zeros_like(cover)                         # the shiny floor
        rows = np.arange(floor + 1, h)
        source = 2 * floor - rows
        ok = source >= 0
        mirror[rows[ok]] = cover[source[ok]]
        back_color = np.zeros_like(color)
        back_color[rows[ok]] = color[source[ok]]
        lay(a, (back_color, mirror), found, np.where(a.y < floor + 9, (a.x + a.y) % 2 == 0, (a.x % 2 == 0) & (a.y % 2 == 0)))
        lay(a, models[f], found, a.y < floor + 60)
        if f >= 56:                                           # a glint crosses the name
            on = (cover > .5) & (np.abs(a.x + a.y * .5 - (f - 56) * w * .2) < 2.2)
            a.fill(on, "white")
        out.append(a)
    return out


def night_drive(radio, w, h):
    tall = h > w
    models = model_frames("night-drive", radio)
    found = with_these(np.concatenate([c[a > .5] for c, a in models.values()]), 10, (255, 48, 64), (255, 226, 110), (255, 140, 124), (90, 226, 255), (20, 12, 40))
    pal = with_colors(dict(n0=(12, 6, 36), n1=(40, 14, 84), n2=(112, 30, 126), white=(255, 250, 255), pink=(255, 84, 190), dim=(74, 26, 110)), found)
    y = 9 if tall else 4
    out = []
    for f in range(FRAMES):
        a = Art(w, h, pal, "n0")
        a.ramp((a.y / (h * .56)) ** 1.5, ["n0", "n1", "n2"])
        twinkle(a, 9, 34, h // 3, ("white", "n2"), f, lambda px, py: not y - 2 < py < y + 14)
        lay(a, models[f], found)

        def neon(i):                                          # the sign comes on a letter at a time, not without trouble
            t = f - 30 - i * 3
            return None if t < 0 else ("white", "pink") if t not in (1, 2, 5) else ("dim", "dim")
        a.logo(radio, (w - logo_width(radio)) // 2, y, "white", "pink", "n1", colors=neon)
        out.append(a)
    return out


def orbit(radio, w, h):
    tall = h > w
    models = model_frames("orbit", radio)
    found = pick(np.concatenate([c[a > .5] for c, a in models.values()]), 10)
    pal = with_colors(dict(s0=(4, 6, 18), s1=(14, 22, 56), s2=(58, 84, 140), air=(92, 176, 250), white=(250, 252, 255), sun=(255, 206, 92)), found)
    y = 5 if tall else 3
    out = []
    for f in range(FRAMES):
        a = Art(w, h, pal, "s0")
        a.ramp(np.clip(1 - np.hypot(a.x - w * .15, a.y - h * .8) / (w * .9), 0, 1) * .8, ["s0", "s1"])
        twinkle(a, 14, 60, h, ("white", "s2"), f, lambda px, py: not (y - 2 < py < y + 13 and f > 32))
        cover = models[f][1] > .5
        grown = cover.copy()                                  # a thin line of air on the sunny side
        grown[:-1, :-1] |= cover[1:, 1:]
        grown[:, :-1] |= cover[:, 1:]
        grown[:-1] |= cover[1:]
        yy, xx = np.nonzero(cover)
        near = np.hypot(a.x - w / 2, a.y - np.median(yy)) < w * .55
        a.fill(grown & ~cover & near, "air")
        lay(a, models[f], found)

        def signal(i):                                        # the name comes down the link
            t = f - 34 - i * 3
            return None if t < 0 else ("air", "air") if t < 2 else ("sun", "white") if t < 4 else ("white", "sun")
        a.logo(radio, (w - logo_width(radio)) // 2, y, "white", "sun", "s1", colors=signal)
        out.append(a)
    return out


def power_on(radio, w, h):
    models = model_frames("power-on", radio)
    found = with_these(np.concatenate([c[a > .5] for c, a in models.values()]), 10, (255, 140, 40), (38, 214, 190), (8, 58, 66), (255, 206, 84))
    pal = with_colors(dict(n0=(8, 10, 26), n1=(20, 26, 60), n2=(44, 50, 108), white=(255, 250, 236), amber=(255, 178, 48), ink=(6, 6, 16)), found)
    out = []
    for f in range(FRAMES):
        a = Art(w, h, pal, "n0")
        lit = .55 if f < 32 else .55 + .45 * min(1, (f - 32) / 5)
        a.ramp(np.clip(1.15 - np.hypot(a.x - w / 2, (a.y - h * .5) * .9) / (w * .62), 0, 1) * lit, ["n0", "n1", "n2"])
        lay(a, models[f], found)
        a.logo(radio, (w - logo_width(radio)) // 2, h - 14, "white", "amber", "ink", move=drop(f, 42, 2, 26))
        out.append(a)
    return out


def big_word(s, size, face="impact.ttf", lean=.18):
    """A slanted word as a mask."""
    f = font(face, max(4, size))
    left, top, right, bottom = f.getbbox(s)
    im = Image.new("L", ((right - left) * 1 + size // 2 + 4, bottom - top + 2))
    ImageDraw.Draw(im).text((2 - left, 1 - top), s, font=f, fill=255)
    im = im.transform(im.size, Image.AFFINE, (1, lean, -lean * im.height * .2 - 1, 0, 1, 0), Image.BILINEAR)
    return np.asarray(im) > 120


def stamp(a, mask, cx, cy, names, edge, depth):
    """A thick word: its side, its outline and a gradient face."""
    mh, mw = mask.shape
    x0, y0 = round(cx - mw / 2), round(cy - mh / 2)
    full = np.zeros((a.h + 2 * mh + 40, a.w + 2 * mw + 40), bool)
    full[y0 + mh + 20:y0 + 2 * mh + 20, x0 + mw + 20:x0 + 2 * mw + 20] = mask
    cut = lambda m: m[mh + 20:mh + 20 + a.h, mw + 20:mw + 20 + a.w]
    fat = full.copy()
    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)):
        fat |= np.roll(full, (dy, dx), (0, 1))
    for d in range(depth, 0, -1):
        a.fill(cut(np.roll(fat, (d, d // 2), (0, 1))), edge[1])
    a.fill(cut(fat), edge[0])
    a.ramp((a.y - y0) / max(1, mh - 1), names, cut(full))


def strike(radio, w, h):
    tall = h > w
    cut = 31
    models = model_frames("strike", radio)
    lane = with_these(np.concatenate([models[f][0][models[f][1] > .5] for f in range(cut)]), 14, (255, 255, 255), (232, 30, 48), (12, 12, 30), (255, 206, 40), (60, 236, 255), (255, 60, 200), (206, 204, 218))
    pins = with_these(np.concatenate([models[f][0][models[f][1] > .5] for f in range(cut, 54)]), 5, (250, 250, 255), (232, 30, 48), (12, 12, 30))
    dark = dict(night=(20, 10, 56), neon=(66, 34, 132))
    show = dict(p0=(70, 14, 150), p1=(196, 24, 170), hot=(255, 60, 120), white=(255, 255, 255), yellow=(255, 232, 56), orange=(255, 138, 20), red=(222, 24, 44),
                ink=(26, 6, 58), steel=(120, 170, 236), blue=(30, 60, 160), gold=(255, 200, 90))
    out = []
    for f in range(FRAMES):
        if f < cut:
            a = Art(w, h, with_colors(dark, lane), "night")
            a.ramp(a.y / h, ["night", "neon"])
            lay(a, models[f], lane)
            if f in (28, 29):                                 # the crash
                r = np.hypot(a.x - w / 2, a.y - h * .55)
                spikes = 10 + 8 * (f - 28) + 7 * (np.sin(np.arctan2(a.y - h * .55, a.x - w / 2) * 9) > 0)
                a.fill(r < spikes, "m3")
                a.fill(r < spikes * .7, "m0")
            out.append(a)
            continue
        a = Art(w, h, with_colors(show, pins), "p0")
        cx, cy = w / 2, h * .42
        angle, r = np.arctan2(a.y - cy, a.x - cx), np.hypot(a.x - cx, a.y - cy)
        ray = ((angle + f * .045) * 7 / math.pi) % 2 < 1
        a.ramp(np.clip(1.2 - r / (w * .75), 0, 1), ["p0", "p1"])
        a.ramp(np.clip(1.25 - r / (w * .8), 0, 1), ["p1", "hot"], ray)
        for k in range(3):                                    # rings of stars flying out
            q = ((f - cut) / 16 + k / 3) % 1
            for i in range(8):
                g = i * math.pi / 4 + k * .4
                sx, sy = cx + math.cos(g) * q * w * .85, cy + math.sin(g) * q * w * .85
                for dx, dy in ((0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)):
                    if q > .45 or (dx, dy) == (0, 0):
                        a.put(sx + dx, sy + dy, "yellow")
        t = f - cut
        size = [60, 42, 29, 20, 15, 18, 19, 18][t] if t < 8 else 18 + (1 if t % 12 < 2 else 0)
        size = size if tall else round(size * 1.25)
        word = lambda: stamp(a, big_word("STRIKE!", size), w / 2 + 1, (24 if tall else 19) + (round(math.sin(t * .4)) if t > 8 else 0), ["white", "yellow", "orange", "red"], ("ink", "blue"), 3)
        if t < 6:
            word()
            lay(a, models[f], pins)
        else:
            lay(a, models[f], pins)
            word()
        # the radio's name in chrome: sky above, a dark horizon, gold below
        top, start = (54 if tall else 42), 43
        for layer in ("ink", "face"):
            b = Art(w, h, {"no": (0, 0, 0), "yes": (255, 255, 255)}, "no")
            b.logo(radio, (w - logo_width(radio)) // 2, top, "yes", "yes", move=drop(f, start, 2, 26))
            on = b.a == 1
            if layer == "ink":
                for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1), (1, 1), (2, 2), (1, 2), (2, 1)):
                    a.fill(np.roll(on, (dy, dx), (0, 1)), "ink")
            else:
                for j in range(-30, 12):
                    k = ["steel", "steel", "white", "white", "white", "blue", "orange", "gold", "gold", "yellow", "white"][min(10, max(0, j))]
                    a.fill(on & (a.y == top + j), k)
                if f >= 58:
                    a.fill(on & (np.abs(a.x + (a.y - top) - (f - 58) * w * .22) < 2), "white")
        out.append(a)
    return out


def aero(radio, w, h, name="aero", keep=((255, 136, 30), (90, 226, 196), (40, 46, 58)), start=36):
    tall = h > w
    bg = gradient(w, h, [(0, (20, 118, 226)), (.35, (92, 190, 250)), (.62, (214, 244, 255))])
    yy, xx = np.mgrid[0:h, 0:w]
    sun = np.exp(-((xx - w * .08) ** 2 + (yy - h * .02) ** 2) / (w * .28) ** 2)[..., None]
    whole = {}
    for f, (color, cover) in model_frames(name, radio).items():
        ribbon = np.zeros((h, w))
        for q in range(2):                                    # slow ribbons of light in the sky
            mid = h * (.3 + .06 * q) + h * .08 * np.sin(xx / w * 4 + f * 2 * math.pi / FRAMES + q * 1.3) - xx * .1
            ribbon += np.exp(-((yy - mid) / 1.3) ** 2) * .3
        sky = np.clip(bg + (1 - bg) * sun * (.8 + .1 * math.sin(f * .2)) + ribbon[..., None], 0, 1)
        whole[f] = color * cover[..., None] + sky * (1 - cover[..., None])
    found = with_these(np.concatenate([whole[f].reshape(-1, 3) for f in range(0, FRAMES, 2)]), 14, *keep)
    pal = with_colors(dict(white=(255, 255, 255), deep=(0, 74, 170)), found)
    top = 4 if tall else 3
    out = []
    for f in range(FRAMES):
        a = Art(w, h, pal, "white")
        a.a = np.array([a.index[f"m{i}"] for i in range(len(found))], np.uint8)[nearest(whole[f], found, .11)]

        def float_up(i):                                      # like bubbles: up, a little too far, and bobbing
            t = f - start - i * 2
            if t < 0:
                return None
            return round((h - top) * (1 - t / 9) ** 2 - 2 * math.sin(math.pi * t / 9)) if t < 9 else round(1.1 * math.sin((t - 9) * .35))
        b = Art(w, h, {"no": (0, 0, 0), "yes": (255, 255, 255)}, "no")
        b.logo(radio, (w - logo_width(radio)) // 2, top + 1, "yes", "yes", move=float_up)
        on = b.a == 1
        for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1), (1, 1)):
            a.fill(np.roll(on, (dy, dx), (0, 1)), "deep")
        a.fill(on, "white")
        out.append(a)
    return out


def dolphin(radio, w, h):
    return aero(radio, w, h, "dolphin", ((22, 62, 160), (36, 90, 196), (226, 244, 255), (16, 120, 214), (60, 190, 240)), 38)


def bold_name(a, radio, y, ink, top, bottom, move=None, glint=None):
    """The radio's name with an outline, so it reads on anything."""
    b = Art(a.w, a.h, {"no": (0, 0, 0), "yes": (255, 255, 255)}, "no")
    b.logo(radio, (a.w - logo_width(radio)) // 2, y, "yes", "yes", move=move)
    on = b.a == 1
    for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1), (1, 1), (-1, -1), (1, -1), (-1, 1), (1, 2), (0, 2)):
        moved = np.zeros_like(on)
        moved[max(0, dy):a.h + min(0, dy), max(0, dx):a.w + min(0, dx)] = on[max(0, -dy):a.h - max(0, dy), max(0, -dx):a.w - max(0, dx)]
        a.fill(moved, ink)
    a.fill(on, top)
    a.fill(on & (a.y >= y + 6), bottom)
    if glint is not None:
        a.fill(on & (np.abs(a.x + (a.y - y) - glint) < 2), top if bottom != top else ink)


def turkey(radio, w, h):
    tall = h > w
    models = model_frames("turkey", radio)
    found = with_these(np.concatenate([c[a > .5] for c, a in models.values()]), 10, (236, 44, 60), (255, 176, 40), (60, 190, 90), (64, 96, 236), (140, 80, 44), (120, 160, 222),
                       (255, 255, 255), (52, 24, 52), (240, 50, 150))
    pal = with_colors(dict(p0=(24, 8, 60), p1=(84, 20, 130), p2=(170, 40, 170), ink=(12, 4, 30)), found)
    cx, ball = w / 2, h * (.05 if tall else .1)
    out = []
    for f in range(FRAMES):
        a = Art(w, h, pal, "p0")
        angle, r = np.arctan2(a.y - ball, a.x - cx), np.hypot(a.x - cx, a.y - ball)
        a.ramp(a.y / (h * .8), ["p0", "p1"])                  # beams from the mirror ball
        a.ramp(np.clip(.95 - r / (h * .95), 0, 1), ["p1", "p2"], ((angle + f * .05) * 9 / math.pi) % 2 < .8)
        lay(a, models[f], found)
        rnd = random.Random(8)                                # its spots of light go round the walls
        for k in range(16):
            x, y = (rnd.uniform(0, w) + f * 1.3) % w, rnd.uniform(0, h * .62)
            if models[f][1][int(y), int(x)] < .5:
                a.put(x, y, "m6")
                a.put(x + 1, y, "m6")
        if 4 <= f < 40:                                       # a strike, another, and a third
            for k, at in enumerate((4, 10, 16)):
                t = f - at
                if t >= 0 and not (f >= 34 and f % 2):
                    stamp(a, big_word("X", [34, 24, 17][t] if t < 3 else 15, lean=0), cx + (k - 1) * 16, 11 if tall else 10, ["m6", "m1", "m0"], ("ink", "p1"), 2)
        elif f >= 40:
            t = f - 40
            size = ([48, 32, 22, 16, 13, 15][t] if t < 6 else 15 + (t % 8 < 2)) + (0 if tall else 3)
            stamp(a, big_word("TURKEY!", size, lean=.1), cx + 1, (12 if tall else 10) + round(math.sin(t * .4)), ["m6", "m1", "m0"], ("ink", "p1"), 2)
        bold_name(a, radio, h - 14, "ink", "m6", "m1", move=drop(f, 46, 2, 26))
        out.append(a)
    return out


def pipes(radio, w, h):
    models = model_frames("pipes", radio)
    found = with_these(np.concatenate([c[a > .5] for c, a in models.values()]), 13, (226, 40, 44), (40, 180, 66), (54, 100, 236), (246, 196, 36), (40, 196, 210), (255, 255, 255))
    pal = with_colors(dict(black=(0, 0, 0), grey=(150, 156, 176)), found)
    out = []
    for f in range(FRAMES):
        a = Art(w, h, pal, "black")
        lay(a, models[f], found)
        wide = min(1, max(0, f - 40) / 6) * (logo_width(radio) // 2 + 3)
        if wide:                                              # a clear plate, so the name reads
            a.fill((np.abs(a.x - w / 2 + .5) <= wide) & (a.y >= h // 2 - 10) & (a.y <= h // 2 + 9), "black")
            for y in (h // 2 - 10, h // 2 + 9):
                a.fill((np.abs(a.x - w / 2 + .5) <= wide) & (a.y == y), "grey")
        bold_name(a, radio, h // 2 - 6, "black", "m5", "m5", move=drop(f, 42, 2, h // 2 + 8), glint=(f - 58) * w * .2 if f >= 58 else None)
        out.append(a)
    return out


def warp(radio, w, h):
    """The tunnel, the flash at its end, and what the website was called."""
    tall, cut = h > w, 45
    models = model_frames("warp", radio)
    found = with_these(np.concatenate([models[f][0][models[f][1] > .5] for f in range(cut)]), 10, (70, 236, 255), (255, 150, 40), (150, 120, 255), (24, 40, 104), (210, 226, 255))
    pal = with_colors(dict(n0=(2, 4, 18), n1=(10, 24, 84), n2=(30, 90, 220), white=(255, 255, 255), ink=(4, 10, 50), sky=(150, 214, 255)), found)
    cx, cy, rnd = w / 2, h / 2, random.Random(6)
    stars = [(rnd.uniform(0, 2 * math.pi), rnd.random(), rnd.uniform(.7, 1.5)) for _ in range(46)]
    out = []
    for f in range(FRAMES):
        a = Art(w, h, pal, "n0")
        r = np.hypot(a.x - cx, a.y - cy)
        if f < cut:
            a.ramp(np.clip(1 - r / (w * .55), 0, 1) ** 1.5, ["n0", "n1", "n2"])
            a.fill(r < max(0, (f - 24) * .28), "white")       # the light at the end
            lay(a, models[f], found)
            a.fill(r < max(0, f - 38) ** 2 * 1.1, "white")
            if f % 16 < 11 and f < 38:
                a.text(w - 24, h - 9, "SKIP", "sky")
        else:
            t = f - cut
            a.ramp(np.clip(1.1 - r / (w * .8), 0, 1), ["n0", "n1", "n2"])
            for angle, start, speed in stars:                 # stars streaming past
                q = (start + f * speed / 20) % 1
                x0, x1 = q * q * w * .95, q * q * w * .95 + 1 + 9 * q * q
                a.line(cx + math.cos(angle) * x0, cy + math.sin(angle) * x0, cx + math.cos(angle) * x1, cy + math.sin(angle) * x1, "white" if q > .5 else "sky")
            wide = w * .5 if t > 5 else w * .5 * t / 5        # a lens flare, naturally
            a.fill((np.abs(a.y - cy) < 1 + 7 * np.exp(-((a.x - cx) / (w * .16)) ** 2)) & (np.abs(a.x - cx) < wide), "n2")
            a.fill((np.abs(a.y - cy) < 1) & (np.abs(a.x - cx) < wide), "sky")
            bold_name(a, radio, h // 2 - 6, "ink", "white", "sky", glint=(t - 8) * w * .16 if t >= 8 else None)
            if t < 4:
                a.fill(r < (4 - t) ** 2 * w * .07, "white")
                if t == 0:
                    a.fill(r >= 0, "white")
        out.append(a)
    return out


def solid_pixels(models, power=.5):
    return np.concatenate([c[a > power] for c, a in models.values()])


def silk(radio, w, h):
    models = model_frames("silk", radio)
    found = pick(solid_pixels(models), 12)
    pal = with_colors(dict(n0=(10, 8, 40), n1=(34, 18, 84), white=(255, 255, 255), ink=(16, 8, 50)), found)
    out = []
    for f in range(FRAMES):
        a = Art(w, h, pal, "n0")
        a.ramp(a.y / h, ["n0", "n1"])
        lay(a, models[f], found)
        bold_name(a, radio, h // 2 - 6, "ink", "white", "white", move=drop(f, 34, 2, h // 2 + 8))
        out.append(a)
    return out


def liquid(radio, w, h):
    models = model_frames("liquid", radio)
    found = pick(solid_pixels(models), 10)
    pal = with_colors(dict(n0=(8, 6, 24), n1=(26, 14, 66), n2=(70, 34, 140), white=(255, 255, 255), pink=(255, 176, 226), ink=(8, 6, 24)), found)
    out = []
    for f in range(FRAMES):
        a = Art(w, h, pal, "n0")
        a.ramp(np.clip(1.1 - np.hypot(a.x - w / 2, a.y - h * .42) / (w * .6), 0, 1) * (.75 + .25 * math.sin(f * .2)), ["n0", "n1", "n2"])
        lay(a, models[f], found)
        bold_name(a, radio, h - 16, "ink", "white", "pink", move=drop(f, 40, 2, 26))
        out.append(a)
    return out


def ripple(radio, w, h):
    models = model_frames("ripple", radio)
    found = pick(solid_pixels(models), 11)
    pal = with_colors(dict(n0=(4, 6, 24), n1=(12, 22, 70), white=(255, 255, 255), mint=(150, 255, 214), ink=(4, 6, 24)), found)
    out = []
    for f in range(FRAMES):
        a = Art(w, h, pal, "n0")
        a.ramp(np.clip(1 - a.y / (h * .4), 0, 1), ["n0", "n1"])
        lay(a, models[f], found)
        bold_name(a, radio, h - 17, "ink", "white", "mint", move=drop(f, 32, 2, h))
        out.append(a)
    return out


def letters(radio, w, h):
    """The name is in the model itself."""
    models = model_frames("letters", radio)
    found = pick(solid_pixels(models), 14)
    pal = with_colors(dict(s0=(196, 178, 255), s1=(255, 214, 236)), found)
    out = []
    for f in range(FRAMES):
        a = Art(w, h, pal, "s0")
        a.ramp(a.y / (h * .55) - .012 * f + .3, ["s0", "s1"])
        lay(a, models[f], found)
        out.append(a)
    return out


def mobile(radio, w, h):
    models = model_frames("mobile", radio)
    found = with_these(solid_pixels(models), 9, (28, 28, 32), (226, 44, 36), (250, 192, 30), (36, 88, 190))
    pal = with_colors(dict(wall=(246, 238, 222), lit=(255, 250, 238), shade=(222, 210, 192)), found)
    out = []
    for f in range(FRAMES):
        a = Art(w, h, pal, "wall")
        a.ramp(np.clip(1.15 - np.hypot(a.x - w * .3, a.y - h * .25) / (w * .8), 0, 1), ["wall", "lit"])
        cover = models[f][1] > .5                             # its shadow on the wall
        cast = np.zeros_like(cover)
        cast[4:, 5:] = cover[:-4, :-5]
        a.fill(cast, "shade")
        lay(a, (models[f][0], np.where(models[f][1] > .3, 1, 0)), found)
        out.append(a)
    return out


def tiles(radio, w, h):
    models = model_frames("tiles", radio)
    found = pick(solid_pixels(models), 13)
    pal = with_colors(dict(ink=(28, 28, 36), cream=(250, 240, 218)), found)
    out = []
    for f in range(FRAMES):
        a = Art(w, h, pal, "ink")
        lay(a, models[f], found)
        t = min(1, max(0, (f - 40) / 6))                      # a paper strip slides in with the name on it
        y = h * 5 // 8 if h > w else h // 2 + 8
        if t:
            edge = round(w * (1 - (1 - t) ** 2))
            strip = a.x < edge
            a.fill(strip & (a.y >= y - 9) & (a.y <= y + 8), "ink")
            a.fill(strip & (a.y >= y - 8) & (a.y <= y + 7), "cream")
            if f >= 46:
                a.logo(radio, (w - logo_width(radio)) // 2, y - 6, "ink", "ink", letters=1 + (f - 46) // 2)
        out.append(a)
    return out


def crane(radio, w, h):
    models = model_frames("crane", radio)
    found = with_these(solid_pixels(models), 11, (255, 252, 246), (226, 58, 52), (206, 196, 214))
    pal = with_colors(dict(s0=(120, 176, 200), s1=(250, 222, 196), s2=(255, 196, 160), sun=(240, 84, 66), cloud=(255, 244, 230)), found)
    out = []
    for f in range(FRAMES):
        a = Art(w, h, pal, "s0")
        a.ramp(a.y / (h * .55), ["s0", "s1", "s2"])
        a.disc(w * .52, h * (.25 if h > w else .3), w * (.24 if h > w else .19), "sun")
        for k, (y, long, speed) in enumerate(((.1, 20, .5), (.27, 26, .3))):
            x = (w * (.2 + .6 * k) - f * speed) % (w + 40) - 30
            for row, cut in ((0, 5), (1, 1), (2, 0)):
                a.rect(x + cut, int(h * y) + row, x + long - cut * 1.5, int(h * y) + row, "cloud")
        lay(a, models[f], found)
        out.append(a)
    return out


def one_line(radio, w, h):
    models = model_frames("one-line", radio)
    found = np.array([(240, 132, 92), (74, 150, 146), (246, 196, 84), (30, 28, 40), (226, 52, 48)], float) / 255
    pal = with_colors(dict(paper=(250, 242, 226), mix1=(150, 86, 70), mix2=(52, 90, 94)), found)
    out = []
    for f in range(FRAMES):
        a = Art(w, h, pal, "paper")
        color, cover = models[f]
        a.a = np.where(cover > .5, np.array([a.index[f"m{i}"] for i in range(5)], np.uint8)[nearest(color, found)], a.a)
        dark = (color.max(-1) < .5) & (cover > .22)           # keeps the thin line whole
        a.fill(dark, "m3")
        a.fill((a.a == a.index["m4"]) & (((color - found[4]) ** 2).sum(-1) > .02), "m3")   # only the earring is red
        out.append(a)
    return out


def hologram(radio, w, h):
    models = model_frames("hologram", radio)
    found = pick(solid_pixels(models), 9)
    pal = with_colors(dict(n0=(2, 4, 16), n1=(6, 18, 50), n2=(12, 44, 92), n3=(24, 90, 140), star=(130, 240, 255)), found)
    rnd = random.Random(8)
    dust = [(rnd.uniform(-.3, .3), rnd.random(), rnd.uniform(.5, 1.2)) for _ in range(26)]
    foot = np.array([m[1][-h // 5:].max(0) > .5 for m in models.values()]).any(0).nonzero()[0]
    cx, half = (foot[0] + foot[-1]) / 2, (foot[-1] - foot[0]) / 2 * .8
    base = h * .9
    out = []
    for f in range(FRAMES):
        a = Art(w, h, pal, "n0")
        up = np.clip((base - a.y) / base, 0, 1)
        cone = np.abs(a.x - cx) < half * (1 + .45 * up)
        glow = min(1, f / 10) * (.88 + .12 * math.sin(f * 1.7))
        a.ramp(np.where(cone & (a.y < base), (1 - up) ** 1.3 * glow, 0), ["n0", "n1", "n2", "n3"])
        for x, y, speed in dust:
            q = (y + f * speed / 50) % 1
            if q < f / 24:
                a.put(cx + x * half * 5 * (1 + .4 * q), base - q * base, "star" if q < .6 else "n3")
        lay(a, models[f], found)
        if f in (39, 40, 52):                                 # it flickers
            a.a[h // 3:h // 3 + 6] = np.roll(a.a[h // 3:h // 3 + 6], 3, 1)
        out.append(a)
    return out


def ink(radio, w, h):
    models = model_frames("ink", radio)
    found = pick(solid_pixels(models), 13)
    pal = with_colors(dict(paper=(246, 238, 220), white=(255, 255, 255), ink=(10, 12, 40)), found)
    rnd = random.Random(3)
    wave = [(k, rnd.uniform(.04, .1), rnd.uniform(0, 6.28)) for k in (2, 3, 5, 7, 11)]
    out = []
    for f in range(FRAMES):
        a = Art(w, h, pal, "paper")
        angle = np.arctan2(a.y - h / 2, a.x - w / 2)          # one drop, spreading over the paper
        shape = 1 + sum(s * np.sin(k * angle + p + f * .05) for k, s, p in wave)
        lay(a, models[f], found, np.hypot(a.x - w / 2, a.y - h / 2) < (2 + 1.0 * f ** 1.25) * shape)
        bold_name(a, radio, h // 2 - 6, "ink", "white", "white", move=drop(f, 38, 2, h // 2 + 8))
        out.append(a)
    return out


def kaleidoscope(radio, w, h):
    models = model_frames("kaleidoscope", radio)
    found = with_these(solid_pixels(models), 14, (12, 10, 20), (20, 40, 130), (230, 44, 80), (255, 180, 40), (20, 160, 170), (124, 50, 180), (255, 240, 210))
    pal = with_colors(dict(dark=(6, 6, 14)), found)
    out = []
    for f in range(FRAMES):
        a = Art(w, h, pal, "dark")
        lay(a, models[f], found, np.hypot(a.x - w / 2 + .5, a.y - h / 2 + .5) < 3 + f * f * .28)
        out.append(a)
    return out


def flat_art(name, colors):
    """For flat colors: each pixel takes the color most of it has, so edges don't mix into a third one."""
    def draw(radio, w, h):
        found = np.array(colors, float) / 255
        pal = with_colors({}, found)
        out = []
        for f in range(FRAMES):
            a = Art(w, h, pal, "m0")
            near = nearest(load(name, radio, f)[0], found)
            votes = np.stack([(near == i).reshape(h, K, w, K).sum((1, 3)) for i in range(len(found))], -1)
            a.a = votes.argmax(-1).astype(np.uint8)
            out.append(a)
        return out
    return draw


def canvas(name, k=15, fixed=(), back=((0, 0, 0), (0, 0, 0)), power=.5):
    """For the plain art: the model on a two-color ground, in its own best colors."""
    def draw(radio, w, h):
        models = model_frames(name, radio)
        some = solid_pixels(models)
        found = with_these(some, k, *fixed) if fixed else pick(some, k)
        pal = with_colors(dict(b0=back[0], b1=back[1]), found)
        out = []
        for f in range(FRAMES):
            a = Art(w, h, pal, "b0")
            if back[0] != back[1]:
                a.ramp(a.y / h, ["b0", "b1"])
            color, cover = models[f]
            lay(a, (color, np.where(cover > power, 1, 0)), found)
            out.append(a)
        return out
    return draw


def pop_art(radio, w, h):
    """Four prints of the same radio, and the inks keep changing places."""
    inks = dict(ink=(24, 20, 40), white=(255, 250, 236), red=(236, 44, 60), pink=(255, 130, 180), yellow=(255, 214, 40), blue=(30, 90, 220), sky=(80, 206, 236), green=(40, 180, 110), violet=(120, 50, 190), orange=(255, 136, 36))
    prints = [("yellow", "orange", "blue", "sky", "red"), ("sky", "white", "red", "pink", "yellow"), ("pink", "red", "violet", "yellow", "sky"), ("green", "yellow", "orange", "white", "pink"),
              ("orange", "yellow", "green", "white", "violet"), ("violet", "pink", "sky", "white", "yellow")]        # ground, dots, body, light, screen
    pw, ph = w // 2, h // 2
    out = []
    for f in range(FRAMES):
        a = Art(w, h, inks, "ink")
        color, cover = shrink(*load("pop-art", radio, f), K * 2)
        level = color @ np.array((.3, .59, .11))
        solid, shine = cover > .5, (color[..., 1] > .6) & (color[..., 0] < .55)
        for q in range(4):
            x0, y0 = q % 2 * pw, q // 2 * ph
            ground, dots, body, light, screen = prints[(q + (f + q * 4) // 16) % 6]
            part = np.full((ph, pw), a.index[ground], np.uint8)
            yy, xx = np.mgrid[0:ph, 0:pw]
            step = yy // 2 % 2
            part[(yy % 2 == 0) & ((xx + 2 * step + f) % 4 < 1 + (yy > ph * .55))] = a.index[dots]
            slip = np.roll(solid, 1, 1)                       # the inks never quite line up
            part[slip] = a.index[body]
            part[solid] = a.index["ink"]
            part[solid & (level > .115)] = a.index[body]
            part[solid & (level > .26)] = a.index[light]
            part[solid & shine] = a.index[screen]
            a.a[y0:y0 + ph, x0:x0 + pw] = part
        out.append(a)
    return out


ART = {"paper-sea": canvas("paper-sea", 14, ((250, 246, 232), (232, 74, 56), (18, 36, 74)), ((255, 176, 150), (255, 224, 190))),
       "starry": canvas("starry", 15, ((255, 250, 200), (255, 222, 92), (16, 26, 78), (12, 26, 34), (24, 54, 46))),
       "boogie": flat_art("boogie", ((22, 22, 26), (222, 36, 32), (24, 72, 168), (250, 206, 26), (206, 208, 206), (248, 244, 234))),
       "op-art": canvas("op-art", 14, ((248, 242, 228), (18, 18, 26), (255, 196, 60), (214, 40, 60), (110, 220, 214), (30, 50, 150))),
       "cut-outs": flat_art("cut-outs", ((250, 190, 40), (232, 84, 60), (38, 110, 90), (246, 150, 170), (30, 66, 150), (240, 232, 212), (20, 24, 40), (250, 236, 206), (232, 44, 44))),
       "koi": canvas("koi", 15, ((250, 170, 196), (255, 226, 232), (252, 206, 70))),
       "threads": canvas("threads", 12, ((250, 240, 220), (90, 226, 230), (236, 60, 130)), ((14, 10, 34), (44, 22, 70)), .2),
       "bloom": canvas("bloom", 15),
       "stairs": canvas("stairs", 13, ((232, 60, 50), (92, 62, 120)), ((132, 190, 206), (255, 226, 206))),
       "fuji": canvas("fuji", 12, ((252, 238, 206), (186, 72, 52), (250, 246, 238), (244, 150, 170), (44, 84, 86), (52, 34, 44)), ((58, 110, 140), (246, 206, 170))),
       "pop-art": pop_art,
       "zen": canvas("zen", 15, ((214, 62, 40), (240, 130, 50), (92, 138, 70))),
       "jellyfish": canvas("jellyfish", 13, ((255, 120, 210), (90, 230, 230), (255, 170, 90), (255, 220, 240)), ((8, 30, 74), (4, 6, 26)), .35),
       "golden-tree": canvas("golden-tree", 11, ((246, 190, 66), (255, 232, 150), (186, 116, 40), (36, 110, 150), (250, 246, 230), (20, 18, 34)), ((22, 14, 40), (66, 26, 56)), .4),
       "deco": canvas("deco", 14, ((16, 30, 46), (24, 70, 84), (236, 180, 76), (255, 230, 164), (190, 96, 50), (10, 16, 28))),
       "circles": flat_art("circles", ((232, 64, 48), (250, 190, 50), (40, 90, 170), (246, 236, 214), (70, 164, 140), (240, 130, 60), (110, 50, 110), (150, 200, 226), (30, 34, 60), (244, 150, 170))),
       "lanterns": canvas("lanterns", 13, ((255, 250, 200), (255, 206, 90), (250, 130, 50), (190, 60, 50), (8, 8, 24)), ((8, 8, 34), (74, 40, 96)), .4),
       "whale": canvas("whale", 13, ((255, 240, 200), (250, 250, 255), (104, 164, 232), (60, 104, 196), (20, 22, 40)), ((12, 14, 50), (92, 66, 140)), .3),
       "soft-clock": canvas("soft-clock", 13, ((130, 206, 226), (30, 28, 54), (250, 196, 70), (224, 52, 60)), ((70, 120, 170), (255, 224, 160)))}
ANIMATIONS = {"blocks": blocks, "night-drive": night_drive, "orbit": orbit, "power-on": power_on, "strike": strike, "aero": aero,
              "turkey": turkey, "pipes": pipes, "dolphin": dolphin, "warp": warp,
              "silk": silk, "liquid": liquid, "ripple": ripple, "letters": letters, "mobile": mobile, "tiles": tiles, "crane": crane,
              "one-line": one_line, "hologram": hologram, "ink": ink, "kaleidoscope": kaleidoscope, **ART}
PICTURES = ["handheld", "sky-island", "vacuum-tubes", "dish-array", "rover", "table-radio", "meadow", "aquarium",
            "eco-city", "arcade-cabinet", "submarine", "lava-lamps"]


def save(name, frames, folder, w, h):
    images = []
    same = [f for f in range(1, FRAMES) if (frames[f].rgb() == frames[f - 1].rgb()).all()]
    assert not same, (name, "frames that don't move would be merged in the GIF", same)
    for f, art in enumerate(frames):
        used, where = np.unique(art.a, return_inverse=True)
        assert len(used) <= 16 and art.a.shape == (h, w), (name, f, len(used))
        image = Image.fromarray(where.reshape(h, w).astype(np.uint8), "P")
        image.putpalette(art.colors[used].tobytes())
        images.append(image)
    assert len(images) == FRAMES
    images[0].save(folder / f"{name}.gif", save_all=True, append_images=images[1:], duration=FRAME_MS, loop=0, optimize=False, disposal=1)


if __name__ == "__main__":
    RENDERS, OUT = Path(sys.argv[1]), Path(sys.argv[2])
    wanted = sys.argv[3:] or [*PICTURES, *ANIMATIONS]
    for radio, (w, h) in RADIOS.items():
        for kind in ("pictures", "animations"):
            (OUT / radio / kind).mkdir(parents=True, exist_ok=True)
        for name in wanted:
            if name in ANIMATIONS:
                save(name, ANIMATIONS[name](radio, w // 2, h // 2), OUT / radio / "animations", w // 2, h // 2)
            else:
                picture(name, radio).save(OUT / radio / "pictures" / f"{name}.png", optimize=True)
            print(radio, name, flush=True)
