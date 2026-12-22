"""The pixel art startup pictures, 160x128. make_pictures.py saves them."""
import math
import random

import numpy as np

from pixel import LOGO_WIDTH, Art

W, H = 160, 128
LX = (W - LOGO_WIDTH * 2) // 2 + 1


def stars(a, seed, n, bottom, bright, dim, keep=lambda x, y: True):
    rnd = random.Random(seed)
    for _ in range(n):
        x, y, b = rnd.randrange(W), rnd.randrange(bottom), rnd.random()
        if keep(x, y):
            a.put(x, y, bright if b > .5 else dim)
            if b > .96:
                for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    a.put(x + dx, y + dy, dim)


def city():
    pal = dict(k0=(14, 8, 44), k1=(44, 16, 84), k2=(104, 28, 112), k3=(188, 52, 116), k4=(250, 116, 104), k5=(255, 184, 120), moon=(255, 244, 196), moon2=(255, 214, 150),
               far=(76, 28, 98), farlit=(168, 60, 118), mid=(40, 18, 70), midlit=(255, 170, 92), near=(16, 10, 36), win=(255, 220, 116), cool=(96, 220, 240), red=(255, 64, 88),
               white=(255, 250, 240), sea=(24, 14, 58), shadow=(60, 12, 70))
    a = Art(W, H, pal, "k0"); shore = 98
    a.ramp(np.clip(a.y / shore, 0, 1) ** 1.15, ["k0", "k1", "k2", "k3", "k4", "k5"])
    stars(a, 2, 66, 50, "white", "k3", lambda x, y: not (2 < y < 30))
    disc = (a.x - 66) ** 2 + (a.y - 60) ** 2 <= 27 ** 2
    a.ramp(np.clip((a.y - 33) / 54, 0, 1), ["moon", "moon", "moon2", "k5", "k4"], disc)
    for y, x0, x1 in ((52, 26, 76), (53, 30, 68), (65, 62, 114), (66, 68, 106), (74, 20, 62)):
        a.rect(x0, y, x1, y, "k4")
    rnd = random.Random(12)

    def row(low, high, body, lit, chance, wide, color2=None):
        x = -3
        while x < W:
            w, h = rnd.randint(*wide), rnd.randint(low, high)
            y = shore - h
            a.rect(x, y, x + w - 1, shore - 1, body)
            if rnd.random() < .4:
                a.rect(x + 2, y - 3, x + w - 3, y, body)
            if rnd.random() < .3:
                a.line(x + w // 2, y - 9, x + w // 2, y, body)
            for wy in range(y + 3, shore - 2, 4):
                for wx in range(x + 2, x + w - 2, 3):
                    if rnd.random() < chance:
                        c = color2 if color2 and rnd.random() < .25 else lit
                        a.put(wx, wy, c); a.put(wx, wy + 1, c)
            x += w + rnd.randint(0, 1)
    row(18, 46, "far", "farlit", .35, (9, 16))
    row(12, 32, "mid", "midlit", .4, (10, 18), "cool")
    tx = 141                                                  # the tower
    a.rect(tx - 8, shore - 50, tx + 8, shore - 1, "near")
    a.rect(tx - 5, shore - 56, tx + 5, shore - 50, "near")
    for y in range(shore - 46, shore - 3, 5):
        for x in range(tx - 6, tx + 6, 4):
            if rnd.random() < .7:
                a.rect(x, y, x + 1, y + 1, "win" if rnd.random() < .75 else "cool")
    for j in range(24):
        half = (24 - j) / 24 * 3
        a.put(tx - half, shore - 57 - j, "near"); a.put(tx + half, shore - 57 - j, "near")
        if j % 4 == 0:
            a.line(tx - half, shore - 57 - j, tx + half, shore - 57 - j, "near")
    a.line(tx, shore - 88, tx, shore - 78, "near")
    a.rect(tx - 1, shore - 90, tx, shore - 89, "red")
    row(4, 13, "near", "win", .3, (8, 20), "cool")
    top = a.a[:shore].copy()                                  # the water mirrors it
    for y in range(shore, H):
        d = y - shore
        wave = round(math.sin(d * .9) * (1 + d * .06) + math.sin(d * .37))
        a.a[y] = np.roll(top[shore - 1 - min(shore - 1, int(d * 1.7))], wave)
    water = a.y >= shore
    a.fill(water & a.dither(np.clip(.38 + (a.y - shore) / 90, 0, 1)), "sea")
    a.fill((a.y == shore), "sea")
    for _ in range(26):
        x, y = rnd.randrange(32, 100), rnd.randrange(shore + 3, H)
        a.rect(x, y, x + rnd.randint(2, 7), y, "k4" if rnd.random() < .6 else "k5")
    a.logo(LX, 5, "white", "k5", "shadow", size=2)
    return a


def aurora():
    pal = dict(n0=(4, 8, 26), n1=(8, 20, 48), n2=(14, 38, 72), n3=(30, 66, 98), g0=(12, 72, 82), g1=(28, 148, 110), g2=(96, 232, 140), g3=(212, 255, 196), v=(110, 66, 160),
               snow=(236, 244, 252), snow2=(168, 196, 224), rock=(62, 84, 122), rock2=(36, 52, 88), pine=(8, 22, 32), pinelit=(26, 62, 70), red=(255, 72, 80), win=(255, 206, 104),
               white=(255, 255, 255), steel=(20, 28, 48), mast=(150, 176, 206))
    a = Art(W, H, pal, "n0")
    a.ramp((a.y / 92) ** 1.2, ["n0", "n1", "n2", "n3"])
    stars(a, 6, 96, 72, "white", "n3", lambda x, y: not (3 < y < 30))
    for base, amp, k, ph, tall, power in ((57, 6, .055, .6, 31, .95), (72, 5, .075, 2.6, 24, .8)):   # curtains of light
        for x in range(W):
            foot = base + amp * math.sin(x * k + ph) + 3 * math.sin(x * k * 2.7 + ph * 2)
            ray = .62 + .38 * math.sin(x * .55 + 2 * math.sin(x * .13 + ph)) * math.sin(x * .21 + ph)
            for y in range(int(foot - tall), int(foot) + 3):
                t = (foot - y) / tall
                glow = power * ray * ((1 - t) ** 1.1 if t > 0 else 1 + t * tall / 3)
                pal_ = ["g3", "g2", "g1", "g0"]
                if 0 <= y < H and glow > (np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]])[y % 4, x % 4] + .5) / 16 * .92:
                    a.put(x, y, "g3" if t < .06 else "g2" if t < .3 else "g1" if t < .6 else "v")

    def mountain(px, py, slope_l, slope_r, foot, lit, shade, snowline, seed):
        rnd = random.Random(seed); edge = 0
        for y in range(py, foot):
            d = y - py
            left, right = px - d * slope_l, px + d * slope_r
            edge += rnd.choice((-1, 0, 0, 1)); edge = max(-3 - d // 8, min(4 + d // 10, edge))
            for x in range(int(left), int(right) + 1):
                sunny = x < px + edge + math.sin(y * .5) * 1.5
                melt = snowline + 6 * math.sin(x * .55 + seed) + 4 * math.sin(x * 1.3)
                if d < melt:
                    a.put(x, y, "snow" if sunny else "snow2")
                else:
                    a.put(x, y, lit if sunny else shade)
    mountain(22, 70, 1.2, 1.1, 114, "rock", "rock2", 13, 4)
    mountain(140, 66, 1.1, 1.2, 114, "rock", "rock2", 14, 9)
    mountain(80, 57, 1.05, 1.1, 114, "rock", "rock2", 24, 2)
    for y in range(37, 58):                                   # the repeater on top
        half = (y - 37) / 20 * 3
        a.put(80 - half, y, "mast"); a.put(80 + half, y, "mast")
        if y % 4 == 0:
            a.line(80 - half, y, 80 + half, y, "mast")
    a.line(80, 32, 80, 38, "mast"); a.rect(79, 30, 80, 31, "red")
    a.rect(87, 57, 96, 63, "steel"); a.rect(86, 56, 97, 56, "snow"); a.rect(89, 59, 91, 61, "win")
    a.rect(0, 111, W, H, "snow2")
    for x in range(W):
        h = 110 + round(2 * math.sin(x * .09) + 1.2 * math.sin(x * .27))
        a.rect(x, h, x, 120, "snow"); a.rect(x, h - 2, x, h - 1, "pine")
    a.fill((a.y > 114) & a.dither((a.y - 114) / 18), "snow2")
    rnd = random.Random(8)
    trees = [(x, rnd.randint(108, 114), rnd.randint(15, 21)) for x in range(-2, 162, 11)] + [(4, 126, 40), (24, 128, 29), (138, 128, 34), (156, 126, 43), (118, 128, 20)]
    for x, foot, tall in trees:
        for j in range(tall):
            half = (j % 7) * .7 + j * .2
            y = foot - tall + j
            a.rect(x - int(half), y, x + int(half), y, "pine")
            if j % 7 >= 5:
                a.rect(x - int(half), y, x - int(half * .35), y, "snow2" if tall > 30 or j % 14 > 7 else "pinelit")
        a.rect(x, foot, x + 1, foot + 2, "pine")
    a.logo(LX, 5, "white", "g2", "n0", size=2)
    return a


def dish():
    pal = dict(d0=(8, 8, 30), d1=(18, 18, 60), d2=(42, 34, 98), d3=(100, 56, 128), d4=(204, 96, 116), d5=(255, 170, 112), dust=(120, 92, 176), dust2=(190, 160, 220), dust3=(255, 226, 214),
               white=(255, 255, 255), L=(236, 238, 246), M=(174, 182, 208), S=(108, 114, 152), D=(56, 56, 92), K=(18, 16, 36), red=(255, 72, 80), win=(255, 214, 112), hill=(34, 24, 62))
    a = Art(W, H, pal, "d0")
    a.ramp((a.y / 110) ** 1.7, ["d0", "d1", "d2", "d3", "d4", "d5"])
    rnd = random.Random(17)
    along = (a.x * .62 + a.y * .78)                           # the Milky Way
    across = (a.x * .78 - a.y * .62) - 62 + 5 * np.sin(along * .07)
    band = np.exp(-(across / 17) ** 2) * np.clip(1.25 - a.y / 88, 0, 1)
    clump = .72 + .28 * np.sin(along * .21 + 1.3) * np.sin(across * .33 + along * .05)
    a.fill(a.dither(band * clump * .62), "dust")
    a.fill(a.dither(np.exp(-(across / 9) ** 2) * clump * np.clip(1.1 - a.y / 84, 0, 1) * .46), "dust2")
    a.fill((np.abs(across - 3 + 3 * np.sin(along * .16)) < 1.8) & (a.y < 66) & a.dither(np.full((H, W), .6)), "d2")
    for _ in range(190):
        x, y = rnd.randrange(W), rnd.randrange(80)
        if rnd.random() < .25 + band[y, x]:
            a.put(x, y, rnd.choice(("white", "dust2", "dust3")))
    for x, y in ((12, 38), (142, 40), (118, 70), (8, 72)):
        a.put(x, y, "white")
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            a.put(x + dx, y + dy, "dust2")
    for x in range(W):
        a.rect(x, 101 + round(4 * math.sin(x * .05 + 1) + 1.5 * math.sin(x * .17)), x, H, "hill")
        a.rect(x, 113 + round(2 * math.sin(x * .06 + 3)), x, H, "K")
    cx, cy, tilt = 50, 68, math.radians(-38)                  # the dish looks up and to the right
    for j in range(27):                                       # pedestal
        half = 5 + j * .17
        for x in range(int(cx - 2 - half), int(cx - 2 + half) + 1):
            side = (x - cx + 2) / half
            a.put(x, 88 + j, "M" if side < -.35 else "S" if side < .4 else "D")
    a.rect(cx - 18, 114, cx + 14, 117, "S"); a.rect(cx - 18, 114, cx + 14, 114, "M")
    a.rect(cx - 5, 107, cx, 113, "K")
    ux, uy = math.cos(tilt + math.pi / 2), math.sin(tilt + math.pi / 2)      # along the rim
    fx, fy = -math.cos(tilt) * -1, math.sin(tilt)                             # where it points
    rx, ry = a.x - cx, a.y - cy
    u, v = rx * ux + ry * uy, rx * fx + ry * fy
    back = (np.abs(u) <= 34) & (v <= 1) & (v >= -17 * (1 - (u / 34) ** 2))
    shade = u / 34 * .55 - v / 34
    a.ramp(np.clip(.45 + shade * .8, 0, 1), ["M", "S", "D", "D"], back)
    for r in (-20, -7, 7, 20):
        a.fill(back & (np.abs(u - r * (1 + v / 60)) < .55), "D")
    face = (u / 34) ** 2 + (v / 9.5) ** 2 <= 1
    a.ramp(np.clip(.5 + u / 80 - v / 30, 0, 1), ["L", "L", "M", "S"], face)
    rim = face & ~((u / 32) ** 2 + (v / 7.9) ** 2 <= 1)
    a.fill(rim, "white")
    a.fill(((u / 20) ** 2 + (v / 5.2) ** 2 <= 1) & ~((u / 19) ** 2 + (v / 4.4) ** 2 <= 1), "S")
    px, py = cx + fx * 27, cy + fy * 27                       # the feed on its legs
    for s in (-30, 30):
        a.line(cx + ux * s, cy + uy * s, px, py, "D")
    a.line(cx + fx * 8, cy + fy * 8, px, py, "S")
    a.disc(px, py, 3, "D"); a.disc(px - .6, py - .6, 1.8, "red")
    for r in (10, 16, 22):
        for deg in range(-72, -3, 2):
            a.put(px + r * math.cos(math.radians(deg)), py + r * math.sin(math.radians(deg)), "dust3" if r < 20 else "dust2")
    a.rect(116, 103, 140, 116, "K"); a.rect(114, 101, 142, 103, "D")
    for x in (121, 129):
        a.rect(x, 107, x + 3, 111, "win")
    a.rect(136, 88, 136, 101, "D"); a.put(136, 87, "red")
    a.logo(LX, 5, "white", "d5", "d0", size=2)
    return a


def terminal():
    pal = dict(case=(38, 44, 52), case2=(62, 72, 84), case3=(20, 24, 30), glass=(4, 18, 12), glass2=(6, 28, 18), dim=(24, 108, 62), mid=(48, 188, 102), on=(120, 255, 160), hot=(214, 255, 226),
               amber=(255, 176, 32), black=(6, 8, 10))
    a = Art(W, H, pal, "case")
    a.fill(a.y < 2, "case2"); a.fill(a.x < 2, "case2"); a.fill(a.y > H - 3, "case3"); a.fill(a.x > W - 3, "case3")
    rounded = lambda x0, y0, x1, y1, r: ((np.maximum(np.maximum(x0 + r - a.x, a.x - x1 + r), 0) ** 2 + np.maximum(np.maximum(y0 + r - a.y, a.y - y1 + r), 0) ** 2) <= r * r)
    a.fill(rounded(6, 4, 153, 111, 12), "case3"); a.fill(rounded(8, 6, 153, 112, 11), "case2")
    glass = rounded(9, 7, 150, 108, 10)
    a.fill(glass, "glass")
    glow = np.clip(1 - np.hypot((a.x - 80) / 78, (a.y - 57) / 58), 0, 1)
    a.fill(glass & a.dither(glow * 1.2), "glass2")
    halo = Art(W, H, pal, "black")
    for art in (halo, a):
        art.logo(LX, 13, "hot", "on", size=2)
        art.text(53, 39, "RADIO MOD", "mid")
        art.rect(18, 49, 141, 49, "dim")
        for i, (left, right) in enumerate((("RF", "FD6818"), ("VHF", "136-174"), ("UHF", "400-520"), ("AIR", "108-136"))):
            y = 54 + i * 10
            art.text(28, y, left, "mid"); art.text(90, y, right, "on")
            for x in range(28 + len(left) * 6 + 3, 86, 4):
                art.put(x, y + 6, "dim")
        art.text(28, 96, "> READY", "on"); art.rect(76, 96, 80, 102, "hot")
    lit = halo.a != halo.index["black"]
    near = np.zeros_like(lit)
    for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
        near |= np.roll(lit, (dy, dx), (0, 1))
    a.fill(near & ~lit & glass & ((a.x + a.y) % 2 == 0), "dim")
    a.fill(glass & (a.y % 4 == 3) & ~lit, "black")            # scan lines
    a.rect(12, 116, 22, 121, "amber"); a.rect(12, 121, 22, 121, "case3")
    for x in range(34, 122, 4):
        a.rect(x, 115, x + 1, 122, "case3")
    for x in (133, 145):
        a.disc(x, 118.5, 4.2, "case3"); a.disc(x - .5, 118, 3, "case2"); a.line(x, 116, x, 118, "case3")
    return a


def operator():
    pal = dict(b0=(18, 66, 92), b1=(26, 92, 116), white=(250, 250, 244), L=(222, 232, 238), M=(156, 176, 194), D=(84, 102, 128), K=(14, 24, 42), face=(16, 30, 52), face2=(28, 48, 76),
               eye=(104, 244, 255), eye2=(222, 255, 255), orange=(255, 136, 44), orange2=(204, 84, 28), yellow=(255, 218, 92), red=(244, 70, 80), blush=(255, 120, 140), desk=(28, 34, 60), desk2=(48, 58, 96))
    sheet = Art(W, 160, pal, "b0"); a = sheet             # drawn taller, then cut to the screen
    angle = np.arctan2(a.y - 74, a.x - 64)
    a.fill((np.floor(angle / (math.pi / 10)) % 2 == 0), "b1")
    def box(x0, y0, x1, y1, r):
        return np.maximum(np.maximum(x0 + r - a.x, a.x - x1 + r), 0) ** 2 + np.maximum(np.maximum(y0 + r - a.y, a.y - y1 + r), 0) ** 2 <= r * r

    def solid(x0, y0, x1, y1, r, light, body, shade):         # an outlined block, lit from the top left
        a.fill(box(x0 - 1, y0 - 1, x1 + 1, y1 + 1, r + 1), "K")
        a.fill(box(x0, y0, x1, y1, r), shade)
        a.fill(box(x0, y0, x1 - 3, y1 - 3, r), body)
        a.fill(box(x0, y0, x1, y1, r) & ~box(x0 + 2, y0 + 2, x1 + 9, y1 + 9, r), light)
    a.line(64, 26, 64, 40, "K"); a.line(63, 26, 63, 40, "M"); a.line(62, 26, 62, 40, "K")           # antenna
    a.disc(63, 23, 4.6, "K"); a.disc(63, 23, 3.5, "red"); a.disc(62, 22, 1.2, "white")
    for r in (10, 16, 22):
        for deg in list(range(-40, 41, 2)) + list(range(140, 221, 2)):
            a.put(63 + r * math.cos(math.radians(deg)), 23 + r * math.sin(math.radians(deg)), "yellow")
            a.put(63 + (r + 1) * math.cos(math.radians(deg)), 23 + (r + 1) * math.sin(math.radians(deg)), "yellow")
    solid(42, 96, 85, 134, 8, "white", "L", "M")                                                    # body
    solid(30, 100, 40, 126, 5, "white", "L", "M"); solid(87, 100, 97, 126, 5, "white", "L", "M")    # arms
    solid(52, 90, 75, 97, 2, "M", "D", "D")
    a.fill(box(33, 39, 94, 92, 14) & ~box(37, 43, 90, 92, 12), "K")                                  # headband
    ring = lambda x0, y0, x1, y1, r, t, c: a.fill(box(x0, y0, x1, y1, r) & ~box(x0 + t, y0 + t, x1 - t, y1 + 40, r - t) & (a.y < 66), c)
    ring(33, 37, 94, 92, 17, 5, "K"); ring(34, 38, 93, 92, 16, 3, "orange")
    solid(37, 43, 90, 88, 11, "white", "L", "M")                                                    # head
    a.fill(box(42, 50, 85, 80, 7), "K"); a.fill(box(43, 51, 84, 79, 6), "face")
    a.fill(box(43, 51, 84, 79, 6) & (a.x - a.y < 2) & (a.x - a.y > -8), "face2")
    for x in (53, 74):
        a.fill(((a.x - x) / 4.2) ** 2 + ((a.y - 62) / 5.6) ** 2 <= 1, "eye"); a.rect(x - 2, 58, x - 1, 60, "eye2")
        a.rect(x - 3 + (-3 if x < 60 else 3), 70, x + 1 + (-3 if x < 60 else 3), 71, "blush")
    for x in range(58, 70):
        a.put(x, 70 + round(3 * math.sin((x - 58) / 11 * math.pi)), "eye"); a.put(x, 71 + round(3 * math.sin((x - 58) / 11 * math.pi)), "eye")
    solid(28, 56, 38, 78, 4, "yellow", "orange", "orange2"); solid(89, 56, 99, 78, 4, "yellow", "orange", "orange2")   # headphones
    for t in range(0, 21):                                    # microphone
        x, y = 33 + t * .95, 79 + 7 * math.sin(t / 20 * math.pi / 2)
        a.rect(int(x), int(y), int(x) + 1, int(y) + 1, "K")
    a.fill(box(51, 83, 60, 89, 3), "K"); a.fill(box(52, 84, 59, 88, 2), "orange")
    a.fill(box(55, 102, 72, 114, 3), "K"); a.fill(box(56, 103, 71, 113, 2), "face2")                 # chest
    for i, h in enumerate((3, 6, 8, 5, 7)):
        a.rect(58 + i * 3, 111 - h, 59 + i * 3, 111, "eye" if i < 3 else "yellow")
    a = Art(W, H, pal, "b0")
    rays = np.arctan2(a.y - 60, a.x - 80)
    a.fill(np.floor(rays / (math.pi / 12)) % 2 == 0, "b1")
    robot = (sheet.a != sheet.index["b0"]) & (sheet.a != sheet.index["b1"])
    for y in range(H):                                        # 16 to the right, 11 up
        cut = robot[y + 11, :W - 16]
        a.a[y, 16:][cut] = sheet.a[y + 11, :W - 16][cut]
    a.rect(0, 97, W, H, "desk"); a.rect(0, 96, W, 96, "K"); a.rect(0, 97, W, 98, "desk2")            # desk
    solid(127, 66, 142, 95, 3, "D", "face2", "K")                                                  # a handheld
    a.rect(130, 50, 132, 65, "K"); a.rect(130, 71, 139, 78, "eye"); a.rect(130, 71, 139, 72, "eye2")
    for y in (82, 86, 90):
        for x in (130, 134, 138):
            a.rect(x, y, x + 1, y + 1, "M")
    a.put(138, 68, "red"); a.put(139, 68, "red")
    solid(16, 83, 29, 95, 2, "white", "L", "M"); a.rect(30, 86, 32, 92, "K"); a.rect(30, 87, 31, 91, "L"); a.rect(30, 88, 30, 90, "desk")   # coffee
    for x, p in ((19, 0), (25, 2)):
        for y in range(68, 80):
            a.put(x + round(1.4 * math.sin((y + p) * .8)), y, "L")
    a.logo(LX, 102, "white", "yellow", "K", size=2)
    return a


PIXEL_PICTURES = {"City lights": city, "Aurora": aurora, "Ground station": dish, "Terminal": terminal, "Operator": operator}
