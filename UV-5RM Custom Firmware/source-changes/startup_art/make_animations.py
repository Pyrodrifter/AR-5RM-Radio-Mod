"""Draw the startup animations in animations/: GIFs of 80x64 pixels, 64 frames, up to 16 colors a frame.

The radio doubles every pixel, so they fill its 160x128 screen. The CPS turns the GIFs into the format in
STARTUP_ANIMATION.md without changing a pixel. Needs numpy and Pillow.
"""
import math
import random
from pathlib import Path

import numpy as np
from PIL import Image

from pixel import LOGO_WIDTH, Art

W, H, FRAMES, FRAME_MS = 80, 64, 64, 60
LX = (W - LOGO_WIDTH) // 2


def drop(f, start, step=2, height=30):
    """Letters fall in one after another and bounce once."""
    def move(i):
        t = f - start - i * step
        if t < 0:
            return None
        return [-height, -height * 5 // 8, -height // 4, 0, -3, -4, -3, 0][t] if t < 8 else 0
    return move


def stars(art, seed, n, bottom, names, f, keep=lambda x, y: True):
    rnd = random.Random(seed)
    for _ in range(n):
        x, y, phase, bright = rnd.randrange(W), rnd.randrange(bottom), rnd.randrange(24), rnd.random()
        if keep(x, y):
            art.put(x, y, names[0] if bright > .45 and (f + phase) % 24 > 3 else names[1])


# ---------------------------------------------------------------- Liftoff
ROCKET = ["......W......", ".....WWG.....", ".....RRr.....", "....RRRRr....", "....WWWGg....", "...WWWWGGg...", "...WWCCCGg...", "...WCCWCCg...",
          "...WCCCCCg...", "...WWCCCGg...", "...WWWWGGg...", "...RRRRRrr...", "...WWWWGGg...", "...WWWWGGg...", "...WWWWGGg...", "..RWWWWGGgr..",
          ".RRWWWWGGgrr.", "RRRWWWWGGgrrr", "RRrWWWWGGgrrr", "RR..DDDDD..rr", "R...DDDDD...r"]


def liftoff():
    pal = dict(n0=(8, 8, 28), n1=(18, 20, 58), n2=(40, 36, 96), n3=(84, 54, 128), n4=(160, 84, 132), white=(248, 252, 248), light=(188, 198, 212),
               mid=(116, 126, 152), dark=(44, 46, 66), red=(232, 52, 60), dred=(144, 24, 52), yellow=(255, 228, 104), orange=(255, 140, 36),
               cyan=(88, 200, 240), ground=(16, 16, 28), warm=(255, 196, 152))
    key = dict(W="white", G="light", g="mid", R="red", r="dred", C="cyan", D="dark")
    base, cx = 51, 53
    rnd = random.Random(5)
    lift = lambda f: 0 if f < 13 else .1 * (f - 13) ** 2
    puffs = []
    for f in range(4, 36):
        for _ in range(3 if f < 26 else 2):
            nozzle = base - lift(f)
            grounded = nozzle > base - 16
            puffs.append((f, cx + rnd.uniform(-2, 2), min(nozzle + 5, base) if not grounded else base - 1,
                          rnd.uniform(-2.3, 2.3) if grounded else rnd.uniform(-.22, .22), rnd.uniform(-.28, -.04) if grounded else rnd.uniform(0, .12),
                          rnd.uniform(2.6, 5) if grounded else rnd.uniform(1.8, 3.2), rnd.randint(22, 34)))
    out = []
    for f in range(FRAMES):
        a = Art(W, H, pal, "n0")
        a.ramp((np.maximum(a.y - 4, 0) / 48) ** 1.25, ["n0", "n1", "n2", "n3", "n4"])
        stars(a, 11, 46, 36, ("white", "n3"), f)
        for x in range(W):                                    # far hills, then the ground
            a.rect(x, 50 - int(2.5 + 2 * math.sin(x * .19) + 1.3 * math.sin(x * .47 + 1)), x, H, "n1")
        a.rect(0, 54, W, H, "ground")
        a.rect(44, 52, 76, 54, "dark")
        a.rect(44, 52, 76, 52, "mid")
        for y in range(20, 52):                               # the tower
            a.put(69, y, "mid"); a.put(74, y, "dark")
            k = y % 5
            a.put(69 + k, y, "dark"); a.put(74 - k, y, "dark")
        for y in (27, 38):
            swing = min(3, max(0, f - 9))
            a.rect(60 + swing * 2, y, 69, y, "mid")
        a.rect(69, 19, 74, 19, "mid"); a.line(71, 13, 71, 19, "mid")
        a.put(71, 12, "red" if f % 10 < 6 else "dred")
        up = lift(f)
        shake = (f % 2) if 6 <= f < 22 else 0
        top = round(base - 20 - up)
        if f >= 5:                                            # the flame
            long = min(16, 3 + (f - 5) * .9) + [0, 2, 1, 3][f % 4]
            for j in range(int(long)):
                t = j / long
                half = (2.6 if t < .3 else 2.6 * (1 - t) * 1.35) + (.5 if (f + j) % 3 == 0 else 0)
                yy = top + 21 + j
                if yy > base + 2:
                    break
                for x in range(-4, 5):
                    if abs(x) <= half:
                        c = "white" if abs(x) < half * .4 and t < .45 else "yellow" if abs(x) < half * .75 and t < .75 else "orange" if t < .9 else "red"
                        a.put(cx + x + shake, yy, c)
        old = [p for p in puffs if f >= p[0]]
        for layer in ("mid", "light", "face"):                # smoke: shade, body, lit side
            for b, x, y, vx, vy, r, life in old:
                t = f - b
                if t >= life:
                    continue
                far = (1 - .93 ** t) / .07
                px, py = x + vx * far, y + vy * t
                size = r * min(1, .45 + t * .1) * min(1, (life - t) / 11)
                hot = t < 5 and up < 40
                if layer == "mid":
                    a.disc(px + .6, py + 1, size, "orange" if hot else "mid")
                elif layer == "light":
                    a.disc(px, py, size - .8, "yellow" if hot else "light")
                elif size > 2:
                    a.disc(px - .8, py - 1, size - 2, "warm" if hot or (up < 25 and abs(px - cx) < 12) else "white")
        if up < 60:
            a.sprite(ROCKET, cx - 6 + shake, top, key)
        a.logo(LX, 14, "white", "yellow", "dred", move=drop(f, 36))
        out.append(a)
    return out


# ---------------------------------------------------------------- Campfire
def campfire():
    pal = dict(s0=(6, 8, 24), s1=(12, 20, 50), s2=(24, 40, 82), s3=(48, 74, 118), tree=(6, 12, 18), pine=(14, 32, 42), soil=(26, 22, 34), lit=(92, 52, 48),
               red=(208, 48, 36), orange=(250, 128, 28), yellow=(255, 214, 80), pale=(255, 248, 208), tent=(38, 74, 92), glow=(232, 156, 72),
               star=(196, 220, 248), body=(66, 76, 92))
    rnd = random.Random(3)
    fw, fh = 17, 26
    heat = np.zeros((fh, fw))
    fires = []
    for f in range(FRAMES + 30):                              # the old demo-scene fire: every cell cools as it rises
        for x in range(fw):
            edge = abs(x - fw // 2) / (fw / 2)
            heat[fh - 1, x] = max(0, 1.12 - edge ** 2 * 1.2) if edge < .92 else 0
        for y in range(fh - 1):
            for x in range(fw):
                sx = min(fw - 1, max(0, x + rnd.choice((-1, 0, 0, 1))))
                pull = .02 + .04 * abs(x - fw // 2) / (fw / 2)
                heat[y, x] = max(0, .5 * heat[y, x] + .5 * heat[y + 1, sx] - rnd.random() * .052 - pull * .5)
        fires.append(heat.copy())
    fires = fires[30:]
    sparks = [(rnd.randrange(-14, FRAMES - 6), rnd.uniform(-3, 3), rnd.uniform(-.35, .35), rnd.uniform(.8, 1.4), rnd.randint(12, 22)) for _ in range(26)]
    pines = [(x, 42, rnd.randint(13, 21)) for x in (-1, 7, 16, 25, 34, 42, 51, 60, 69, 78)]
    fx, fy = 40, 55
    out = []
    for f in range(FRAMES):
        a = Art(W, H, pal, "s0")
        a.ramp((a.y / 42) ** 1.2, ["s0", "s1", "s2", "s3"])
        stars(a, 21, 60, 32, ("star", "s3"), f, lambda x, y: not (1 < y < 19 and LX - 3 < x < W - LX + 3))
        if 9 <= f < 19:                                       # a shooting star
            t = f - 9
            for k in range(7):
                a.put(76 - t * 6 + k * 1.6, 19 + t * .7 - k * .3, "pale" if k < 2 else "star" if k < 4 else "s3")
        for x, foot, tall in pines:
            for j in range(tall):
                half = (j % 6) * .55 + j * .17
                a.rect(x - int(half), foot - tall + j, x + int(half), foot - tall + j, "tree")
        a.rect(0, 41, W, H, "soil")
        flick = [0, 1, 2, 1, 0, 2, 1, 2][f % 8]
        a.fill(((a.x - fx) / (29 + flick)) ** 2 + ((a.y - fy) / (7 + flick * .4)) ** 2 < 1, "lit")
        shade = ((a.x - fx) / (36 + flick)) ** 2 + ((a.y - fy) / (10 + flick * .4)) ** 2
        a.fill((shade < 1) & (a.a == a.index["soil"]) & a.dither(np.full((H, W), .5)), "lit")
        for j in range(19):                                   # the tent, lit from inside and by the fire
            half = j * .72
            a.rect(14 - half, 30 + j, 14 + half, 30 + j, "tent")
            a.rect(14 + half * .15, 30 + j, 14 + half, 30 + j, "glow" if (j + flick) % 9 and j > 2 else "tent")
            if j > 5:
                a.rect(14 - (j - 5) * .3, 30 + j, 14 + (j - 5) * .3, 30 + j, "tree" if j < 17 else "tent")
        a.line(14, 28, 14, 30, "tent")
        for i, (x0, x1) in enumerate(((-9, 7), (-7, 9))):     # logs
            a.line(fx + x0, fy + (3 if i else 0), fx + x1, fy + (0 if i else 3), "tree")
            a.line(fx + x0, fy + (2 if i else -1), fx + x1, fy + (-1 if i else 2), "red")
        for y in range(fh):
            for x in range(fw):
                v = fires[f][y, x]
                c = "pale" if v > .84 else "yellow" if v > .6 else "orange" if v > .34 else "red" if v > .16 else None
                if c:
                    a.put(fx - fw // 2 + x, fy - fh + 2 + y, c)
        for b, x, vx, vy, life in sparks:
            t = f - b
            if 0 <= t < life:
                a.put(fx + x + vx * t + math.sin(t * .6 + x) * .9, fy - 14 - vy * t, "yellow" if t < 5 else "orange" if t < life * .6 else "red")
        a.rect(60, 51, 70, 57, "tree")                        # a radio on a stump
        a.line(60, 52, 60, 57, "red")
        a.rect(61, 51, 69, 51, "glow")
        a.rect(62, 39, 67, 50, "body")
        a.line(62, 40, 62, 50, "orange")
        a.rect(63, 41, 66, 44, "star" if f % 16 < 13 else "s3")
        for y in (46, 48):
            for x in (63, 65):
                a.put(x, y, "tree")
        a.line(66, 30, 66, 38, "star")
        a.put(63, 38, "red" if f % 8 < 4 else "tree")
        for wave in range(3):                                 # its signal
            r = (f - 4 + wave * 5) % 15 + 2
            if f > 4 and r < 13:
                for deg in range(200, 341, 4):
                    x, y = 66 + r * math.cos(math.radians(deg)), 29 + r * math.sin(math.radians(deg))
                    if 0 <= x < W and 17 < y < H and (r < 8 or deg % 8 == 0):
                        a.put(x, y, "star" if r < 7 else "s3")
        t = f - 22

        def shades(i):
            k = t - i * 3
            return None if k < 0 else ("s3", "s2") if k < 2 else ("orange", "red") if k < 4 else ("pale", "yellow" if (f + i) % 7 else "orange")
        a.logo(LX, 4, "pale", "yellow", colors=shades)
        out.append(a)
    return out


# ---------------------------------------------------------------- Visitors
SAUCER = ["..........ccccc..........", "........ccwwcccc.........", ".......ccwwccccccc.......", ".......cwcccccccCc.......", "....LLLLLLLLLLLLLLLLL....",
          "..LLLLLLLLLLLLLLLLLMMMM..", "LLLLLLLLLLLLLLLMMMMMMMMMD", ".DD1DDDD2DDDD1DDDD2DDD1D.", "...DDDDDDDDDDDDDDDDDDD...", ".......DDDDDDDDDDD......."]
COW = ["#.......#...", "##########..", "#####w####.#", "..#ww#####.#", "..#ww##w####", "..########..", "..#.#..#.#..", "..#.#..#.#.."]


def visitors():
    pal = dict(s0=(8, 6, 26), s1=(22, 14, 56), s2=(46, 28, 92), s3=(88, 52, 128), hill=(10, 14, 22), grass=(22, 52, 48), beam=(64, 168, 124),
               beam2=(136, 244, 164), pale=(224, 255, 212), L=(220, 228, 240), M=(144, 154, 180), D=(70, 76, 108), cyan=(96, 212, 240),
               yellow=(255, 224, 88), red=(248, 72, 92), white=(255, 255, 255))
    top = lambda x: 53 + 2.6 * math.sin(x * .07 + 2.1) + 1.2 * math.sin(x * .23)
    out = []
    for f in range(FRAMES):
        a = Art(W, H, pal, "s0")
        a.ramp((a.y / 54) ** 1.3, ["s0", "s1", "s2", "s3"])
        stars(a, 8, 60, 46, ("white", "s3"), f)
        moon = (a.x - 11) ** 2 + (a.y - 11) ** 2 <= 30
        a.fill(moon & ((a.x - 14) ** 2 + (a.y - 9) ** 2 > 24), "L")
        for x in range(W):
            a.rect(x, int(top(x)), x, H, "hill")
        # Where the saucer is: in from the right, a hover, then away
        if f < 14:
            t = 1 - (1 - f / 14) ** 3
            x, y = 100 - 60 * t, 3 + 7 * t + 2 * math.sin(f * .7)
        elif f < 47:
            x, y = 40 + 1.6 * math.sin((f - 14) * .28), 10 + 1.2 * math.sin((f - 14) * .45)
        elif f < 51:
            x, y = 40 + (f - 46) * 1.5, 10 + (f - 46) * .8
        else:
            t = f - 50
            x, y = 46 - t * t * 2.3, 13 - t * t * .6
        x, y = round(x), round(y)
        reach = 0 if f < 16 else min(1, (f - 15) / 6) if f < 42 else max(0, 1 - (f - 41) / 5)
        if reach:                                             # the beam
            y0, y1 = y + 5, y + 5 + reach * 44
            inside = (a.y >= y0) & (a.y <= y1)
            half = 4 + (a.y - y0) * .62
            off = np.abs(a.x - x)
            a.fill(inside & (off <= half) & a.dither(np.where((a.y + f) % 8 < 3, .8, .5)), "beam")
            a.fill(inside & (off <= half * .55) & a.dither(np.where((a.y + f) % 8 < 3, .62, .32)), "beam2")
            a.fill(inside & (np.abs(off - half) < .7), "beam2")
            for px in range(W):                               # and its light on the grass
                g = int(top(px))
                if abs(px - x) < 30 * reach and reach > .8:
                    a.rect(px, g, px, g + (2 if abs(px - x) < 20 else 1), "beam")
        else:
            for px in range(W):
                a.put(px, int(top(px)), "grass")
        for px, py, tall in ((72, 0, 13),):                   # a small mast
            g = int(top(px))
            a.line(px, g - tall, px, g, "D"); a.line(px - 3, g - tall + 4, px + 3, g - tall + 4, "D"); a.line(px - 2, g - tall + 7, px + 2, g - tall + 7, "D")
            a.put(px, g - tall - 1, "red" if f % 12 < 6 else "D")
        a.sprite(COW, 7, int(top(11)) - 7 - (1 if f in (18, 19, 48, 49) else 0), {"#": "white", "w": "hill"})
        if f >= 22:                                           # the name comes down in the beam
            low = min(1, (f - 22) / 15)
            ly = round(12 + 20 * low * (2 - low))
            hot = f < 44
            glint = (f - 54) * 7
            if hot:                                           # a dark edge keeps it readable
                for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (-1, 1), (1, -1)):
                    a.logo(LX + dx, ly + dy, "hill", "hill", below=y + 9)
            a.logo(LX, ly, "pale" if hot else "white", "beam2" if hot else "yellow", "hill" if hot else "s1", below=y + 9 if f < 47 else None)
            if not hot and 0 <= glint < 86:
                face = (a.a == a.index["yellow"]) & (a.y >= ly) & (a.y < ly + 11) & (np.abs(a.x + (a.y - ly) - glint) < 3)
                a.fill(face, "white")
        if f >= 51:                                           # its streak
            for k in range(1, 9):
                t = f - 50 - k * .13
                a.put(46 - t * t * 2.3 + 12, 13 - t * t * .6 + 5, "cyan" if k < 4 else "s3")
        lamp = lambda n: "yellow" if (f // 2 + n) % 2 else "red"
        a.sprite(SAUCER, x - 12, y - 4, {"c": "cyan", "C": "M", "w": "white", "L": "L", "M": "M", "D": "D", "1": lamp(0), "2": lamp(1)})
        out.append(a)
    return out


# ---------------------------------------------------------------- Lighthouse
BOAT = [".....#.....", ".....#s....", ".....#ss...", "...s.#sss..", "..ss.#ssss.", ".sss.#sssss", ".....#.....", "RRRRRRRRRRR", ".rrrrrrrrr.", "..rrrrrrr.."]


def lighthouse():
    pal = dict(s0=(6, 10, 30), s1=(12, 26, 58), s2=(24, 50, 92), s3=(56, 92, 132), w0=(6, 22, 42), w1=(14, 46, 76), w2=(40, 100, 132), foam=(176, 220, 228),
               beam=(255, 240, 172), haze=(132, 138, 134), white=(240, 240, 232), shade=(156, 166, 188), red=(216, 54, 54), dred=(132, 28, 50),
               rock=(16, 18, 30), lamp=(255, 252, 224))
    lx, ly, sea = 66, 21, 46
    out = []
    for f in range(FRAMES):
        a = Art(W, H, pal, "s0")
        a.ramp((a.y / sea) ** 1.3, ["s0", "s1", "s2", "s3"])
        stars(a, 33, 50, 32, ("white", "s3"), f, lambda x, y: not (1 < y < 16 and LX - 3 < x < W - LX + 3))
        turn = 2 * math.pi * (f / 32) + math.pi * .5
        for k in (0, math.pi):                                # two beams, seen from the side as they turn
            c, toward = math.cos(turn + k), math.sin(turn + k)
            reach = 84 * abs(c)
            if reach < 4:
                continue
            along = (a.x - lx) * (1 if c > 0 else -1)
            half = 1.6 + along * (.11 + .12 * max(0, toward))
            level = np.clip(1.25 - along / reach, 0, 1) * (1 if toward > 0 else .62)
            mask = (along > 0) & (along <= reach) & (a.y < sea)
            off = np.abs(a.y - ly + along * .02)
            a.fill(mask & (off <= half) & a.dither(level * .8), "haze")
            a.fill(mask & (off <= half * .62) & a.dither(level * 1.05), "beam")
        for y in range(sea, H):                               # the sea, nearer waves longer and quicker
            d = (y - sea) / (H - sea)
            for x in range(W):
                v = math.sin(x * (.75 - .42 * d) + f * (.2 + .22 * d) + y * 2.1) + .5 * math.sin(x * .21 - f * .12 + y)
                a.put(x, y, "w2" if v > 1.15 - .2 * d else "w1" if v > .1 else "w0")
        a.fill((a.y == sea) & ((a.x + f // 3) % 9 < 6), "w2")
        glow = max(0, math.sin(turn), math.sin(turn + math.pi))
        for y in range(sea + 1, H - 2):                       # the lamp on the water
            if (y + f // 2) % 3 and abs(math.sin(y * 1.7 + f * .5)) < .4 + glow * .5:
                w = 1 + (y - sea) // 7
                x = 34 + round(1.5 * math.sin(y * .9 + f * .35))
                if abs(math.cos(turn)) > .55:
                    a.rect(x - w, y, x + w, y, "haze")
        bob = round(1.2 * math.sin(f * .2)); bx = 10 + f // 12
        a.sprite(BOAT, bx, 43 + bob, {"#": "shade", "s": "white", "R": "red", "r": "dred"})
        a.rect(bx - 1, 53 + bob, bx + 11, 53 + bob, "foam" if f % 8 < 5 else "w2")
        water = a.copy()
        rock = ((a.x - 68) / 15) ** 2 + ((a.y - 57) / 11) ** 2 < 1
        a.fill(rock, "rock")
        a.fill(rock & (np.roll(rock, 1, 0) == 0), "s2")
        for x in range(50, W):                                # surf at the rock
            h = 58 + round(1.6 * math.sin(x * .8 + f * .4))
            if (x + f // 2) % 5:
                a.put(x, h, "foam")
            a.a[h + 1:, x] = water.a[h + 1:, x]
            if (x * 7 + f) % 13 == 0:
                a.put(x, h - 2, "foam")
        for y in range(ly + 4, 49):                           # the tower
            half = 3.2 + (y - ly - 4) * .085
            band = (y - ly - 4) // 5 % 2
            for x in range(int(lx - half), int(lx + half) + 1):
                side = (x - lx) / half
                a.put(x, y, ("dred" if side > .25 else "red") if band else ("shade" if side > .25 else "white"))
        a.rect(lx - 5, ly + 3, lx + 5, ly + 3, "shade")
        a.rect(lx - 3, ly - 2, lx + 3, ly + 2, "rock")
        a.rect(lx - 2, ly - 2, lx + 2, ly + 2, "lamp" if glow > .8 else "beam")
        a.rect(lx - 3, ly - 3, lx + 3, ly - 3, "red"); a.rect(lx - 2, ly - 4, lx + 2, ly - 4, "red"); a.rect(lx - 1, ly - 5, lx + 1, ly - 5, "dred"); a.put(lx, ly - 6, "shade")
        a.rect(lx - 1, 43, lx, 46, "rock")
        if glow > .93:                                        # it looks straight at you
            for x, y in ((0, 1), (1, 0), (0, -1), (-1, 0)):
                a.line(lx + x * 4, ly + y * 4, lx + x * 9, ly + y * 9, "lamp")
            a.disc(lx, ly, 3.4, "lamp")

        def shades(i):
            t = f - 10 - (5 - i) * 2
            if t < 0:
                return None
            return ("lamp", "beam") if t < 3 or glow > .55 else ("white", "beam")
        a.logo(LX - 4, 3, "white", "beam", "s2", colors=shades)
        out.append(a)
    return out


ANIMATIONS = {"liftoff": liftoff, "campfire": campfire, "visitors": visitors, "lighthouse": lighthouse}


def save(name, frames, folder):
    images = []
    for f, art in enumerate(frames):
        used, back = np.unique(art.a, return_inverse=True)
        assert len(used) <= 16 and art.a.shape == (H, W), (name, f, len(used))
        image = Image.fromarray(back.reshape(H, W).astype(np.uint8), "P")
        image.putpalette(art.colors[used].tobytes())
        images.append(image)
    images[0].save(folder / f"{name}.gif", save_all=True, append_images=images[1:], duration=FRAME_MS, loop=0, optimize=False, disposal=1)


if __name__ == "__main__":
    folder = Path(__file__).resolve().parent / "animations"
    folder.mkdir(exist_ok=True)
    for name, draw in ANIMATIONS.items():
        frames = draw()
        assert len(frames) == FRAMES
        save(name, frames, folder)
        print(name, (folder / f"{name}.gif").stat().st_size, "bytes")
