"""The Blender scenes behind the 3D startup pictures and animations. Runs inside Blender (5.x).

  build(name, radio)   makes one scene, named like "Orbit UV-21R", and returns it
  render(scene, folder)   renders it, four times the final size, with a clear background

finish_3d.py turns the renders into the PNGs and GIFs the CPS uses.
"""
import math
import os
import random

import bmesh
import bpy
from mathutils import Matrix, Vector, noise

RADIOS = {"UV-21R": (128, 160), "AR-5RM": (160, 128)}
FRAMES, OVER = 64, 4
LOGO = {}            # the letters from pixel.py, filled in by whoever runs this
S = None             # the scene being built
TALL = True
NAME = ""


# ---------------------------------------------------------------- helpers
def lin(c):
    return tuple((v / 255 / 12.92 if v <= 10 else ((v / 255 + .055) / 1.055) ** 2.4) for v in c) + (1,)


def mat(color, glow=0, rough=.6, metal=0):
    """glow > 0 shows the exact color whatever the light, times glow."""
    name = f"{color} {glow} {rough} {metal}"
    if name in bpy.data.materials:
        return bpy.data.materials[name]
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    t = m.node_tree
    t.nodes.clear()
    out = t.nodes.new("ShaderNodeOutputMaterial")
    if glow:
        n = t.nodes.new("ShaderNodeEmission")
        n.inputs["Color"].default_value = lin(color)
        n.inputs["Strength"].default_value = glow
    else:
        n = t.nodes.new("ShaderNodeBsdfPrincipled")
        n.inputs["Base Color"].default_value = lin(color)
        n.inputs["Roughness"].default_value = rough
        n.inputs["Metallic"].default_value = metal
    t.links.new(n.outputs[0], out.inputs["Surface"])
    m.diffuse_color = lin(color)
    return m


def add(name, data, loc=(0, 0, 0), rot=(0, 0, 0), parent=None, scale=(1, 1, 1)):
    o = bpy.data.objects.new(name, data)
    S.collection.objects.link(o)
    o.location, o.rotation_euler, o.scale = loc, rot, scale
    o.parent = parent
    return o


def empty(name, loc=(0, 0, 0), rot=(0, 0, 0), parent=None):
    return add(name, None, loc, rot, parent)


def solid(name, bm, m, **where):
    me = bpy.data.meshes.new(name)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(me)
    bm.free()
    for one in (m if isinstance(m, (list, tuple)) else [m]):
        me.materials.append(one)
    return add(name, me, **where)


def poly(name, verts, faces, m, **where):
    bm = bmesh.new()
    vs = [bm.verts.new(v) for v in verts]
    for f in faces:
        bm.faces.new([vs[i] for i in f])
    return solid(name, bm, m, **where)


def box(name, size, m, bevel=0, taper=1, **where):
    """taper scales the top."""
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1)
    for v in bm.verts:
        k = taper if v.co.z > 0 else 1
        v.co = Vector((v.co.x * size[0] * k, v.co.y * size[1] * k, v.co.z * size[2]))
    if bevel:
        bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel, segments=2, affect="EDGES", profile=.5)
    return solid(name, bm, m, **where)


def cyl(name, r, h, m, r2=None, n=24, smooth=True, **where):
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, segments=n, radius1=r, radius2=r if r2 is None else r2, depth=h)
    if smooth:
        for f in bm.faces:
            f.smooth = len(f.verts) == 4
    return solid(name, bm, m, **where)


def ball(name, r, m, detail=3, smooth=True, **where):
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=detail, radius=r)
    for f in bm.faces:
        f.smooth = smooth
    return solid(name, bm, m, **where)


def lathe(name, profile, m, n=32, smooth=True, **where):
    """profile: (radius, height) pairs, turned round Z."""
    verts = [(r * math.cos(2 * math.pi * i / n), r * math.sin(2 * math.pi * i / n), z) for r, z in profile for i in range(n)]
    faces = [(j * n + i, j * n + (i + 1) % n, (j + 1) * n + (i + 1) % n, (j + 1) * n + i) for j in range(len(profile) - 1) for i in range(n)]
    o = poly(name, verts, faces, m, **where)
    for p in o.data.polygons:
        p.use_smooth = smooth
    return o


def ring(name, r, thick, m, arc=(0, 360), n=48, **where):
    """A flat ring in the XZ plane, facing the camera."""
    pts, a0, a1 = [], math.radians(arc[0]), math.radians(arc[1])
    for i in range(n + 1):
        a = a0 + (a1 - a0) * i / n
        for q in (r - thick / 2, r + thick / 2):
            pts.append((q * math.cos(a), 0, q * math.sin(a)))
    return poly(name, pts, [(2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2) for i in range(n)], m, **where)


def rod(name, a, b, r, m, n=8, parent=None):
    a, b = Vector(a), Vector(b)
    o = cyl(name, r, (b - a).length, m, n=n, parent=parent)
    o.location = (a + b) / 2
    o.rotation_euler = (b - a).to_track_quat("Z", "Y").to_euler()
    return o


def light(kind, loc, target, power, color=(255, 255, 255), size=2):
    d = bpy.data.lights.new(kind, kind)
    d.energy, d.color = power, lin(color)[:3]
    if kind == "AREA":
        d.size = size
    if kind == "SUN":
        d.angle = .05
    o = add(kind.title(), d, loc)
    o.rotation_euler = (Vector(target) - Vector(loc)).to_track_quat("-Z", "Y").to_euler()
    return o


def camera(loc, target, across):
    """across: the horizontal angle of view in degrees."""
    d = bpy.data.cameras.new("Camera")
    d.sensor_fit, d.angle, d.clip_end = "HORIZONTAL", math.radians(across), 1000
    o = add("Camera", d, loc)
    aim(o, target)
    S.camera = o
    return o


def aim(o, target, roll=0):
    o.rotation_euler = ((Vector(target) - o.location).to_track_quat("-Z", "Y") @ Matrix.Rotation(roll, 3, "Z").to_quaternion()).to_euler()


def world(color, power=1):
    w = bpy.data.worlds.new(S.name)
    w.use_nodes = True
    n = next(x for x in w.node_tree.nodes if x.type == "BACKGROUND")
    n.inputs["Color"].default_value, n.inputs["Strength"].default_value = lin(color), power
    S.world = w


def key(o, f, **values):
    for k, v in values.items():
        setattr(o, k, v)
        o.keyframe_insert(k, frame=f)


def smooth(t):
    t = min(1, max(0, t))
    return t * t * (3 - 2 * t)


# ---------------------------------------------------------------- shared models
def handheld(parent, screen_glow=True):
    """A radio about 2.2 wide and 4.6 tall, standing on z = 0 and facing -Y. The UV-21R gets its upright screen."""
    black, dark, grey = mat((44, 48, 56), rough=.45), mat((24, 26, 32), rough=.7), mat((112, 120, 132), rough=.5)
    orange = mat((255, 128, 24), rough=.5)
    box("Body", (2.2, 1.15, 4.4), black, bevel=.16, parent=parent, loc=(0, 0, 2.2))
    box("Battery", (1.9, .5, 3.6), dark, bevel=.1, parent=parent, loc=(0, .7, 1.9))
    cyl("Collar", .3, .35, dark, parent=parent, loc=(-.68, .1, 4.5))
    cyl("Antenna", .2, 3.6, black, r2=.13, parent=parent, loc=(-.68, .1, 6.3))
    cyl("Knob", .3, .42, grey, n=12, smooth=False, parent=parent, loc=(.6, .1, 4.6))
    box("Top light", (.36, .2, .12), mat((255, 60, 50), 1), parent=parent, loc=(0, -.3, 4.42))
    box("Talk key", (.14, .55, 1.1), orange, bevel=.05, parent=parent, loc=(-1.13, 0, 3.1))
    sw, sh = (1.3, 1.62) if TALL else (1.66, 1.3)
    top = 4.05
    box("Bezel", (sw + .22, .1, sh + .22), dark, bevel=.04, parent=parent, loc=(0, -.58, top - sh / 2))
    screen = box("Screen", (sw, .06, sh), mat((90, 226, 196), 1) if screen_glow else mat((22, 38, 40), rough=.3), parent=parent, loc=(0, -.63, top - sh / 2))
    low = top - sh - .22
    rows = 4
    step = (low - .35) / rows
    for r in range(rows):
        for c in range(4):
            box("Key", (.36, .12, step * .62), orange if c == 3 and r == 0 else grey, bevel=.03, parent=parent, loc=(-.69 + c * .46, -.6, low - step * (r + .5)))
    return screen, sw, sh, top


def lattice(parent, base, height, z0, m, r=.04, bays=7, tip=.12):
    """A four-legged mast."""
    half = lambda t: base / 2 * (1 - t) + tip / 2 * t
    legs = [(-1, -1), (1, -1), (1, 1), (-1, 1)]
    for x, y in legs:
        rod("Leg", (x * half(0), y * half(0), z0), (x * half(1), y * half(1), z0 + height), r, m, 6, parent)
    for i in range(bays):
        a, b = i / bays, (i + 1) / bays
        for (x, y), (u, v) in zip(legs, legs[1:] + legs[:1]):
            rod("Brace", (x * half(a), y * half(a), z0 + height * a), (u * half(b), v * half(b), z0 + height * b), r * .7, m, 5, parent)


def satellite(parent):
    gold, white, blue, line = mat((250, 176, 52), rough=.35), mat((232, 236, 240)), mat((36, 92, 204), rough=.35), mat((150, 196, 246))
    box("Bus", (1.1, 1.1, 1.5), gold, bevel=.06, parent=parent)
    box("Band", (1.16, 1.16, .3), white, parent=parent, loc=(0, 0, .3))
    for s in (-1, 1):
        rod("Boom", (s * .5, 0, 0), (s * 1.1, 0, 0), .07, white, parent=parent)
        box("Panel", (2.9, .07, 1.3), blue, parent=parent, loc=(s * 2.55, 0, 0))
        for i in range(5):
            box("Rib", (.07, .1, 1.36), line, parent=parent, loc=(s * (1.1 + i * .725), 0, 0))
        for z in (-.66, 0, .66):
            box("Rib", (2.9, .1, .06), line, parent=parent, loc=(s * 2.55, 0, z))
    lathe("Dish", [(.0, 0), (.3, .06), (.55, .2), (.75, .42)], white, n=16, parent=parent, loc=(0, 0, -1.25), rot=(math.pi, 0, 0))
    rod("Feed", (0, 0, -1.2), (0, 0, -1.85), .05, gold, parent=parent)
    ball("Tip", .1, mat((255, 72, 60), 1), 1, parent=parent, loc=(0, 0, -1.9))


def earth(parent, r, detail=5):
    """Land, sea and ice, a color for each face."""
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=detail, radius=r)
    high = lambda p: noise.noise(p * 1.5 + Vector((3.1, 1.7, .4))) + .5 * noise.noise(p * 3.2 + Vector((1, 5, 2)))
    for v in bm.verts:
        h = high(v.co.normalized())
        v.co *= 1 + max(0, h - .06) * .05
    for f in bm.faces:
        p = f.calc_center_median().normalized()
        h = high(p)
        cold = abs(p.z) + .12 * noise.noise(p * 5)
        f.material_index = 4 if cold > .9 else 0 if h < .0 else 1 if h < .08 else 2 if h < .34 else 3
    mats = [mat((20, 66, 158), rough=1), mat((38, 122, 196), rough=1), mat((62, 158, 74)), mat((176, 148, 84)), mat((236, 244, 250))]
    return solid("Earth", bm, mats, parent=parent)


# ---------------------------------------------------------------- animations
def blocks():
    """The name, one cube for each of its pixels. When it faces the camera a cube is exactly one pixel."""
    w, h = (64, 80) if TALL else (80, 64)
    world((90, 90, 130), .55)
    far = 150
    camera((0, -far, 0), (0, 0, 0), math.degrees(2 * math.atan(w / 2 / far)))
    light("SUN", (-40, -80, 70), (0, 0, 0), 3.0, (255, 246, 232))
    light("SUN", (60, 10, -40), (0, 0, 0), 2.2, (120, 90, 255))
    wide = sum(len(LOGO[c][0]) for c in NAME) + 10
    left, up = (w - wide) // 2 - w / 2, 5
    middle = empty("Name", (0, 2, up - 5.5))
    warm = [(255, 226, 92), (255, 190, 70), (255, 140, 74), (250, 92, 92), (226, 62, 126), (168, 54, 160)]
    rnd, cubes, at = random.Random(6), [], left
    for i, ch in enumerate(NAME):
        for j, row in enumerate(LOGO[ch]):
            for k, on in enumerate(row):
                if on == "#":
                    cubes.append((i, at + k + .5, 5 - j, box("Cube", (1, 1, 1), mat(warm[j * 6 // 11], rough=.7), parent=middle)))
        at += len(LOGO[ch][0]) + 2
    for i, x, z, o in cubes:
        r, a0, dz = rnd.uniform(9, 34), rnd.uniform(0, 2 * math.pi), rnd.gauss(0, 4) + rnd.uniform(-1, 1) * (24 if TALL else 14)
        start = 10 + i * 2.4 + rnd.uniform(0, 5)
        spin = Vector([rnd.uniform(-.35, .35) for _ in range(3)])
        size = rnd.uniform(1.3, 2.2)
        for f in range(FRAMES):
            a = a0 + f * (.05 + 1.1 / r)
            swarm = Vector((r * math.cos(a), r * math.sin(a), dz + 3 * math.sin(a * 2)))
            t = smooth((f - start) / 14)
            if t < 1:
                key(o, f, location=swarm.lerp(Vector((x, 0, z)), t), rotation_euler=spin * f * (1 - t), scale=[size + (1 - size) * t] * 3)
            else:
                key(o, f, location=(x, 0, z), rotation_euler=(0, 0, 0), scale=(1, 4, 1))
                break
    for f in range(FRAMES):                                   # then it turns once, and stops facing you
        t = smooth((f - 40) / 17)
        key(middle, f, rotation_euler=(0, 0, 2 * math.pi * t))


def night_drive():
    world((70, 40, 120), .7)
    light("SUN", (0, 60, 22), (0, 0, 0), 2.6, (255, 110, 150))
    light("SUN", (-20, -40, 30), (0, 0, 0), 2.0, (150, 170, 255))
    period, cell, far, half = 32, 2, 104, 30
    hill = lambda x, y: 0 if abs(x) <= 6 else (abs(x) - 6) ** .8 * (.9 + 1.5 * noise.noise(Vector((x * .19, 3 * math.cos(2 * math.pi * y / period), 3 * math.sin(2 * math.pi * y / period))))) * .75
    xs, ys = range(-half, half + 1, cell), range(-period * 2, far + period, cell)
    verts = [(x, y, max(0, hill(x, y))) for y in ys for x in xs]
    n = len(xs)
    faces = [(j * n + i, j * n + i + 1, (j + 1) * n + i + 1, (j + 1) * n + i) for j in range(len(ys) - 1) for i in range(n - 1)]
    land = poly("Hills", verts, faces, mat((34, 14, 66)))
    wires = poly("Grid", verts, faces, mat((214, 50, 190), 1), loc=(0, 0, .03))
    thin = wires.modifiers.new("Wire", "WIREFRAME")
    thin.thickness, thin.use_even_offset = .11, False
    road = [land, wires]
    box("Road", (5.4, 300, .1), mat((20, 14, 40), rough=.8), loc=(0, 100, .06))
    for s in (-1, 1):
        box("Edge", (.16, 300, .1), mat((90, 226, 255), 1), loc=(s * 2.7, 100, .09))
    dashes = empty("Dashes")
    for y in range(-64, 130, 4):
        box("Dash", (.18, 1.8, .1), mat((255, 214, 96), 1), parent=dashes, loc=(0, y, .09))
    road.append(dashes)
    for f in range(FRAMES + 1):
        for o in road:
            key(o, f, location=(0, -f * period / FRAMES * 2 % period, o.location.z))
    R, y0, bands = 33, 210, 14                                # the sun, in strips
    top, low = (255, 232, 110), (255, 58, 140)
    zc = 17
    for i in range(bands):
        a, b = 1 - 2 * i / bands, 1 - 2 * (i + 1) / bands
        gap = 0 if i < 6 else (i - 5) * .011
        b += gap
        if a <= b:
            continue
        t = i / (bands - 1)
        steps = 5
        pts = [(s * R * math.sqrt(max(0, 1 - q * q)), 0, R * q) for s in (-1, 1) for q in ([a + (b - a) * k / steps for k in range(steps + 1)] if s < 0 else [b + (a - b) * k / steps for k in range(steps + 1)])]
        pts = [p for k, p in enumerate(pts) if k == 0 or (Vector(p) - Vector(pts[k - 1])).length > 1e-4]
        poly("Sun", pts, [tuple(range(len(pts)))], mat(tuple(round(top[k] + (low[k] - top[k]) * t) for k in range(3)), 1), loc=(0, y0, zc))
    car = empty("Car", (0, 9, 0))
    paint, glass, dark = mat((186, 196, 222), rough=.35), mat((26, 24, 52), rough=.2), mat((18, 16, 28))
    box("Lower body", (2.1, 4.5, .5), paint, bevel=.08, parent=car, loc=(0, 0, .62))
    box("Bumper", (2.0, .3, .34), dark, parent=car, loc=(0, -2.2, .42))
    cab = [(-.95, -1.5, .86), (.95, -1.5, .86), (.95, 1.3, .86), (-.95, 1.3, .86), (-.68, -.7, 1.42), (.68, -.7, 1.42), (.68, .3, 1.42), (-.68, .3, 1.42)]
    poly("Cabin", cab, [(0, 1, 2, 3), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], glass, parent=car)
    box("Roof", (1.3, 1.0, .06), paint, parent=car, loc=(0, -.2, 1.44))
    box("Wing", (2.0, .35, .07), paint, parent=car, loc=(0, -2.05, 1.12))
    for s in (-1, 1):
        box("Wing post", (.08, .25, .3), dark, parent=car, loc=(s * .75, -2.05, .96))
        box("Tail light", (.72, .06, .17), mat((255, 48, 64), 1), parent=car, loc=(s * .6, -2.27, .72))
        for y in (-1.4, 1.45):
            cyl("Wheel", .38, .3, dark, parent=car, loc=(s * .92, y, .38), rot=(0, math.pi / 2, 0))
    whip = rod("Antenna", (.78, -1.2, .85), (.9, -1.75, 2.7), .035, mat((230, 236, 250), 1), parent=car)
    cam = camera((0, 0, 3), (0, 20, 2), 54 if TALL else 62)
    for f in range(FRAMES):                                   # from beside the tail light up to the view down the road
        t = smooth(f / 30)
        lean = math.sin(f * 2 * math.pi / 32)
        key(car, f, location=(.55 * lean, 9, .03 * (f % 2)), rotation_euler=(0, .03 * lean, -.05 * math.cos(f * 2 * math.pi / 32)))
        a, b = Vector((3.3, 3.6, .8)), Vector((0, 0.2 if TALL else 1.4, 3.3 if TALL else 2.9))
        cam.location = a.lerp(b, t)
        aim(cam, Vector((-.3, 9, 1.0)).lerp(Vector((0, 30, 5.2 if TALL else 3.6)), t), .12 * (1 - t))
        key(cam, f, location=cam.location, rotation_euler=cam.rotation_euler)


def orbit():
    world((30, 40, 80), .35)
    light("SUN", (-60, -45, 40), (0, 0, 0), 4.0, (255, 246, 230))
    light("SUN", (40, 20, -30), (0, 0, 0), .5, (90, 140, 255))
    tilt = empty("Tilt", (0, 0, 0), (.25, .35, 0))
    globe = earth(tilt, 10)
    for f in range(FRAMES + 1):
        key(globe, f, rotation_euler=(0, 0, 2.2 + f * .03))
    craft = empty("Satellite")
    satellite(craft)
    cam = camera((0, -40, 0), (0, 0, 0), 38 if TALL else 46)
    here = Vector((0, -40, 6))
    for f in range(FRAMES):
        t = f / (FRAMES - 1)
        s = smooth(t * 1.12)
        cam.location = here
        key(cam, f, location=here)
        aim(cam, (0, 0, 5.6 if TALL else 3.4))
        key(cam, f, rotation_euler=cam.rotation_euler)
        # from beside the lens, over the globe, to its place under the name
        p0, p1, p2, p3 = (Vector((2.9, -33.5, 7.6)), Vector((-3.5, -28, 6.6)), Vector((-9, -16, 7)), Vector((5.4, -11, 8.4) if TALL else (9.5, -11, 6.8)))
        u = 1 - s
        p = p0 * u ** 3 + p1 * 3 * u * u * s + p2 * 3 * u * s * s + p3 * s ** 3
        key(craft, f, location=p, rotation_euler=(.35 + .5 * u, .5 - 1.6 * u, -.5 + 2.6 * u), scale=[.62 + .1 * u] * 3)


def power_on():
    world((60, 70, 120), .5)
    camera((0, -21, 4.4), (0, 0, 3.1 if TALL else 3.0), 25 if TALL else 39)
    light("AREA", (-7, -9, 11), (0, 0, 3), 3200, (255, 222, 186), 4)
    light("AREA", (8, 3, 7), (0, 0, 3), 4200, (70, 150, 255), 4)
    light("AREA", (0, -14, 2), (0, 0, 3), 1100, (255, 255, 255), 6)
    lathe("Stand", [(0, -.5), (3.4, -.5), (3.4, -.12), (3.2, 0), (0, 0)], mat((52, 58, 84), rough=.5), n=40)
    ring_mat = mat((255, 176, 40), 1)
    lathe("Stand light", [(3.42, -.36), (3.42, -.24)], ring_mat, n=40)
    spot = empty("Place")
    radio = empty("Radio", parent=spot)
    screen, sw, sh, top = handheld(radio, screen_glow=False)
    lit = empty("Screen light", (0, -.68, top - sh / 2), parent=radio)
    box("Picture", (sw, .04, sh), mat((38, 214, 190), 1), parent=lit)
    for k, wide in enumerate((.72, .5, .62)):                 # lines of text
        box("Line", (sw * wide, .06, .13), mat((8, 58, 66), 1), parent=lit, loc=(-sw * (.88 - wide) / 2, -.02, sh * (.24 - .24 * k)))
    for f in range(FRAMES):
        if f < 14:                                            # falls in, turning
            z, turn, squash = 9 * (1 - (f / 14) ** 2), -5.6 + 4.2 * f / 14, 1
        else:
            t = f - 14
            z = max(0, 1.5 * math.sin(math.pi * t / 7)) if t < 7 else max(0, .4 * math.sin(math.pi * (t - 7) / 4)) if t < 11 else 0
            squash = 1 - .1 * max(0, 1 - t / 2) if t < 2 else 1
            turn = -1.4 * (1 - smooth(t / 20)) + (.42 * math.sin((t - 20) * .13) if t > 20 else 0)
        key(radio, f, location=(0, 0, z), rotation_euler=(0, 0, turn), scale=(2 - squash, 2 - squash, squash))
        on = f >= 32 and f != 34
        key(lit, f, scale=(1, 1, 1) if on else (.001, .001, .001))
    arcs = mat((255, 206, 84), 1)
    for k in range(5):                                        # waves from the antenna, once it is on
        for side in ((-40, 40), (140, 220)):
            w = ring("Wave", 1, .16, arcs, side, 16, loc=(-.68, 0, 8.1))
            for f in range(FRAMES):
                t = (f - 36 - k * 7) / 14
                key(w, f, scale=[.7 + 3.6 * t] * 3 if 0 <= t < 1 else [.001] * 3)


# ---------------------------------------------------------------- pictures
def handheld_picture():
    world((40, 50, 90), .35)
    camera((-2.2, -17, 3.0), (0 if TALL else 2.75, 0, 3.0 if TALL else 3.6), 33 if TALL else 43)
    light("AREA", (-7, -7, 9), (0, 0, 3), 900, (255, 190, 120), 3)
    light("AREA", (7, 4, 6), (0, 0, 3.5), 2600, (40, 170, 255), 3)
    light("AREA", (-7, 6, 4), (0, 0, 3.5), 1500, (255, 80, 130), 3)
    spot = empty("Radio", (0, 0, 0), (0, 0, .42))
    screen, sw, sh, top = handheld(spot)
    dark = mat((6, 50, 60), 1)
    z = top - sh / 2
    for k, wide in enumerate((.76, .5, .66)):
        box("Line", (sw * wide, .05, .15), dark, parent=spot, loc=(-sw * (.84 - wide) / 2, -.67, z + sh * (.26 - .26 * k)))
    lathe("Rock", [(0, -1.4), (2.6, -1.4), (3.0, -.7), (2.5, -.12), (0, 0)], mat((66, 70, 92), rough=.9), n=9, smooth=False)
    for r in (1.0, 1.7, 2.4, 3.1):
        for arc in ((-38, 38), (142, 218)):
            ring("Wave", r, .1, mat((255, 184, 64), 1), arc, loc=(-.62, .1, 7.9 if TALL else 8.0))


def tree(at, tall, parent=None, greens=((40, 120, 84), (58, 150, 92))):
    cyl("Trunk", .07, tall * .3, mat((104, 70, 52)), n=6, parent=parent, loc=(at[0], at[1], at[2] + tall * .12))
    for i in range(3):
        cyl("Needles", tall * (.3 - .07 * i), tall * .42, mat(greens[i % 2]), r2=.01, n=7, smooth=False, parent=parent, loc=(at[0], at[1], at[2] + tall * (.4 + .24 * i)))


def sky_island():
    world((130, 160, 220), .75)
    camera((9, -15, 8.5), (0, 0, 1.2) if TALL else (-2.4, -1.4, .9), 33 if TALL else 47)
    light("SUN", (-14, -12, 16), (0, 0, 0), 3.4, (255, 226, 178))
    light("SUN", (10, 10, -6), (0, 0, 0), 1.2, (150, 110, 255))
    rnd, rings = random.Random(12), []
    n = 18
    for r, z, jag in ((.01, -4.6, 0), (.9, -3.6, .3), (1.9, -2.3, .4), (3.0, -1.0, .35), (3.5, -.35, .2)):
        rings.append([((r + rnd.uniform(-jag, jag)) * math.cos(2 * math.pi * i / n), (r + rnd.uniform(-jag, jag)) * math.sin(2 * math.pi * i / n), z + rnd.uniform(-jag, jag) * .7) for i in range(n)])
    verts = [v for one in rings for v in one]
    poly("Rock", verts, [(j * n + i, j * n + (i + 1) % n, (j + 1) * n + (i + 1) % n, (j + 1) * n + i) for j in range(4) for i in range(n)], mat((128, 96, 120), rough=.9))
    edge = [(x * 1.03, y * 1.03) for x, y, _ in rings[-1]]
    poly("Grass", [(x, y, -.45) for x, y in edge] + [(x * .97, y * .97, 0) for x, y in edge], [tuple(range(n, 2 * n))] + [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)], mat((112, 190, 92)))
    red, white = mat((226, 66, 62)), mat((240, 240, 244))
    lattice(empty("Mast", (.7, .9, 0)), 1.25, 5.2, 0, mat((236, 90, 74)), .055, 7)
    rod("Whip", (.7, .9, 5.2), (.7, .9, 6.3), .04, white)
    ball("Lamp", .15, mat((255, 76, 66), 1), 2, loc=(.7, .9, 6.35))
    for z, turn in ((3.4, -.7), (4.2, .9)):
        lathe("Dish", [(0, 0), (.22, .05), (.42, .2)], white, n=14, loc=(.7 + .3 * math.sin(turn), .9 - .42, z), rot=(math.pi / 2, 0, turn))
    box("Cabin", (1.35, 1.1, .8), mat((214, 160, 104)), loc=(-1.25, -.7, .4))
    poly("Roof", [(-.85, -.72, 0), (.85, -.72, 0), (.85, .72, 0), (-.85, .72, 0), (-.85, 0, .62), (.85, 0, .62)], [(0, 1, 5, 4), (2, 3, 4, 5), (0, 4, 3), (1, 2, 5), (0, 1, 2, 3)], mat((176, 62, 74)), loc=(-1.25, -.7, .78))
    box("Window", (.34, .04, .3), mat((255, 226, 120), 1), loc=(-1.5, -1.26, .46))
    box("Door", (.28, .04, .5), mat((92, 58, 60)), loc=(-.95, -1.26, .26))
    for x, y, tall in ((-2.5, .4, 1.7), (-1.9, 1.5, 2.1), (-.7, 1.9, 1.7), (2.4, .2, 1.8), (2.3, -1.2, 1.3), (1.9, 1.7, 2.0), (-2.6, -.8, 1.2), (.4, 2.5, 1.5)):
        tree((x, y, 0), tall)
    for i in range(6):
        ball("Stone", rnd.uniform(.1, .2), mat((150, 146, 164), rough=.9), 1, False, loc=(rnd.uniform(-.2, 2), rnd.uniform(-2.6, -1.4), .04))
    cloud = mat((250, 246, 255))
    for x, y, z, k in (((-3.4, -1.5, -2.6, .8), (3.6, -1, -2.2, .72), (3.3, 2, 3.0, .55), (-3.0, 2, 3.6, .5)) if TALL else ((-5.6, -1, -1.6, .85), (5.4, -1, -1.9, .85), (5.2, 2, 2.6, .7), (-5.4, 2, 2.4, .6))):
        for dx, r in ((-1, .55), (0, .85), (.95, .62), (1.7, .36)):
            ball("Cloud", r * k, cloud, 2, loc=(x + dx * k, y + dx * k * .5, z + r * .3 * k), scale=(1, 1, .72))
    for r in (.75, 1.25, 1.75):
        for arc in ((-36, 36), (144, 216)):
            w = ring("Wave", r, .1, mat((255, 250, 236), 1), arc, loc=(.7, .9, 6.35))
            w.rotation_euler = (0, 0, .54)


def vacuum_tubes():
    world((60, 40, 50), .3)
    camera((0, -15, 3.3), (0, 0, 2.35 if TALL else 2.3), 27.5 if TALL else 40)
    light("AREA", (-6, -6, 9), (0, 0, 2), 420, (150, 180, 255), 3)
    light("AREA", (6, 5, 7), (0, 0, 2), 700, (255, 110, 70), 4)
    metal, dark, orange = mat((120, 124, 140), rough=.4), mat((34, 34, 44), rough=.5), mat((255, 134, 36), 1.0)
    box("Chassis", (40, 6, 1.3), mat((58, 60, 78), rough=.45), bevel=.12, loc=(0, 0, -.65))
    for x, y, k in (((-1.95, 0, 1), (1.95, 0, 1), (0, 1.7, 1.18)) if TALL else ((-4.1, .2, 1), (-1.4, .2, 1), (1.4, .2, 1), (4.1, .2, 1))):
        t = empty("Tube", (x, y, 0), parent=None)
        t.scale = [k] * 3
        cyl("Socket", .92, .3, dark, parent=t, loc=(0, 0, .15))
        cyl("Base", .74, .55, mat((58, 44, 48), rough=.4), parent=t, loc=(0, 0, .5))
        for s in (-1, 1):                                     # the glass, as the rim and highlights you'd see
            pts = [(.66, .8), (.86, 1.15), (.9, 1.9), (.9, 2.8), (.72, 3.35), (.34, 3.66), (.12, 3.95)]
            for (a, b), (c, d) in zip(pts, pts[1:]):
                rod("Glass", (s * a, 0, b), (s * c, 0, d), .035, mat((196, 170, 190), 1), parent=t)
        ball("Tip", .13, mat((214, 196, 214), 1), 2, parent=t, loc=(0, 0, 3.95))
        rod("Shine", (-.62, -.6, 1.3), (-.62, -.6, 2.9), .05, mat((236, 232, 255), 1), parent=t)
        for s in (-1, 1):
            box("Plate", (.42, .5, 1.6), metal, parent=t, loc=(s * .43, 0, 2.05))
        box("Filament", (.2, .2, 1.72), mat((255, 206, 120), 1.0), parent=t, loc=(0, -.1, 2.05))
        for z in (1.05, 3.05):
            cyl("Mica", .7, .07, mat((226, 216, 206)), parent=t, loc=(0, 0, z))
        cyl("Getter", .42, .16, mat((255, 120, 44), 1), parent=t, loc=(0, 0, 3.3), n=16)
        d = bpy.data.lights.new("Glow", "POINT")
        d.energy, d.color, d.shadow_soft_size = 130, lin((255, 120, 40))[:3], .5
        add("Glow", d, (0, -1.2, 1.5), parent=t)
    for i in range(-3, 4):
        cyl("Screw", .16, .1, metal, n=8, loc=(i * 2.4, -3.0, -.65), rot=(math.pi / 2, 0, 0))


def big_dish(at, size, pitch, turn):
    """A radio telescope on its tripod."""
    foot = empty("Telescope", at, (0, 0, turn))
    foot.scale = [size] * 3
    white, grey = mat((236, 238, 246), rough=.6), mat((132, 138, 166))
    for a in range(3):
        q = 2 * math.pi * a / 3 + .5
        rod("Leg", (1.1 * math.cos(q), 1.1 * math.sin(q), 0), (.25 * math.cos(q), .25 * math.sin(q), 1.9), .11, white, parent=foot)
    lathe("Track", [(0, 0), (1.35, 0), (1.35, .16), (0, .16)], grey, n=18, parent=foot)
    box("Turret", (.9, .8, .7), white, bevel=.06, parent=foot, loc=(0, 0, 2.05))
    head = empty("Head", (0, 0, 2.5), (pitch, 0, 0), foot)
    bowl = [(.0, .0), (.5, .05), (1.0, .2), (1.5, .45), (1.95, .8)]
    lathe("Dish", bowl + [(2.0, .78)] + [(r + .02, z - .12) for r, z in reversed(bowl[1:])], white, n=28, parent=head)
    box("Counterweight", (.8, .8, .5), grey, parent=head, loc=(0, 0, -.3))
    for a in range(3):
        q = 2 * math.pi * a / 3
        rod("Strut", (1.4 * math.cos(q), 1.4 * math.sin(q), .4), (.12 * math.cos(q), .12 * math.sin(q), 1.9), .045, grey, 6, head)
    cyl("Feed", .22, .3, mat((255, 140, 60)), parent=head, loc=(0, 0, 1.95))


def dish_array():
    world((90, 70, 140), .55)
    camera((-3.2, -12, 1.5), (.9 if TALL else 1.8, 0, 3.4 if TALL else 2.9), 42 if TALL else 58)
    light("SUN", (-14, -9, 8), (0, 0, 0), 4.2, (255, 176, 122))
    light("SUN", (12, 8, 10), (0, 0, 0), 1.6, (150, 120, 255))
    poly("Plain", [(-300, -40, 0), (300, -40, 0), (300, 400, 0), (-300, 400, 0)], [(0, 1, 2, 3)], mat((108, 66, 92), rough=1))
    rnd = random.Random(2)
    pts = [(x * 6 - 180, 170, max(1.5, 9 + 7 * noise.noise(Vector((x * .31, 0, 1))) + rnd.uniform(-1, 1))) for x in range(61)]
    poly("Ridge", pts + [(180, 170, 0), (-180, 170, 0)], [tuple(range(63))], mat((74, 44, 102), 1))
    for i in range(6):
        big_dish((-.6 + i * 3.1, -1.5 + i * 6.4, 0), 1, -.62, .5)
    for s in (-.8, .8):
        rod("Rail", (-9 + s, -24, .05), (30 + s, 56, .05), .05, mat((214, 130, 120)), 5)
    for i in range(40):
        x, y = rnd.uniform(-14, 16), rnd.uniform(-9, 26)
        ball("Scrub", rnd.uniform(.08, .2), mat((70, 48, 78), rough=1), 1, False, loc=(x, y, .03), scale=(1.4, 1.4, .8))


def rover():
    world((200, 130, 110), .55)
    camera((-7.5, -11, 3.6), (0 if TALL else 1.0, 0, 3.5 if TALL else 2.5), 31 if TALL else 42)
    light("SUN", (-12, -5, 9), (0, 0, 0), 3.9, (255, 224, 190))
    light("SUN", (10, 8, 4), (0, 0, 0), .9, (255, 120, 90))
    bm, rnd = bmesh.new(), random.Random(8)
    bmesh.ops.create_grid(bm, x_segments=70, y_segments=70, size=45)
    for v in bm.verts:
        p, d = v.co, max(0, v.co.length - 3.5)
        v.co.z = .12 * noise.noise(p * .9) + min(1, d / 10) * 1.5 * (noise.noise(p * .14 + Vector((4, 2, 0))) + .15)
    solid("Ground", bm, mat((206, 98, 62), rough=1), loc=(0, 28, -.05))
    for x, y, h, w in ((-22, 74, 8, 15), (6, 90, 6, 20), (33, 72, 10, 13), (58, 80, 7, 20)):
        lathe("Mesa", [(w, 0), (w * .72, h * .5), (w * .56, h), (0, h * 1.02)], mat((168, 74, 62), rough=1), n=11, smooth=False, loc=(x, y, -1))
    for _ in range(26):
        x, y, r = rnd.uniform(-7, 9), rnd.uniform(-4, 14), rnd.uniform(.08, .34)
        if abs(x) > 2.3 or abs(y) > 2.2:
            ball("Stone", r, mat((150, 68, 54), rough=1), 1, False, loc=(x, y, 0), scale=(1.2, 1, .8))
    white, grey, black, gold = mat((240, 238, 236)), mat((140, 142, 156)), mat((44, 42, 52)), mat((246, 178, 64), rough=.35)
    car = empty("Rover", (0, 0, .05), (0, 0, .12))
    box("Body", (2.3, 1.5, .6), white, bevel=.06, parent=car, loc=(0, 0, 1.25))
    box("Belly", (1.9, 1.1, .3), gold, parent=car, loc=(0, 0, .85))
    box("Solar deck", (2.9, 2.1, .07), mat((34, 64, 130), rough=.35), parent=car, loc=(.05, 0, 1.6))
    for i in range(-2, 3):
        box("Rib", (.05, 2.14, .1), mat((170, 190, 226)), parent=car, loc=(.05 + i * .58, 0, 1.6))
    for s in (-1, 1):
        rod("Rocker", (-1.2, s * .95, .62), (.2, s * .9, 1.12), .06, grey, parent=car)
        rod("Rocker", (.2, s * .9, 1.12), (1.3, s * .95, .5), .06, grey, parent=car)
        for x in (-1.3, 0, 1.3):
            cyl("Wheel", .42, .36, black, n=14, smooth=False, parent=car, loc=(x, s * 1.12, .42), rot=(math.pi / 2, 0, 0))
            cyl("Hub", .2, .4, grey, n=10, parent=car, loc=(x, s * 1.12, .42), rot=(math.pi / 2, 0, 0))
    rod("Mast", (-.95, -.3, 1.6), (-.95, -.3, 3.1), .08, white, parent=car)
    box("Head", (.4, .8, .36), white, bevel=.05, parent=car, loc=(-1.0, -.3, 3.25))
    for y in (-.52, -.08):
        cyl("Eye", .13, .08, mat((70, 200, 255), 1), parent=car, loc=(-1.22, y, 3.25), rot=(0, math.pi / 2, 0))
        cyl("Eye rim", .17, .05, black, parent=car, loc=(-1.2, y, 3.25), rot=(0, math.pi / 2, 0))
    rod("Dish post", (.7, .3, 1.6), (.7, .3, 2.35), .06, grey, parent=car)
    lathe("Dish", [(0, 0), (.4, .06), (.75, .25), (.98, .5)], white, n=24, parent=car, loc=(.7, .3, 2.4), rot=(.35, -.5, 0))
    rod("Dish feed", (.7, .3, 2.4), (.35, .05, 3.15), .035, grey, parent=car)
    ball("Feed tip", .09, mat((255, 80, 60), 1), 1, parent=car, loc=(.35, .05, 3.15))
    rod("Whip", (1.25, .7, 1.6), (1.35, .75, 4.1), .03, white, parent=car)


def table_radio():
    world((70, 44, 60), .45)
    camera((-3.4, -14, 4.2), (0, 0, 2.55 if TALL else 2.0), 30 if TALL else 35)
    light("AREA", (-7, -7, 9), (0, 0, 2), 1000, (255, 206, 160), 3)
    light("AREA", (7, 5, 7), (0, 0, 2), 1100, (80, 120, 255), 3)
    teal, cream, brass, dark = mat((36, 142, 150), rough=.35), mat((246, 232, 204), rough=.5), mat((236, 172, 76), rough=.3), mat((40, 34, 52), rough=.7)
    poly("Table", [(-60, -30, 0), (60, -30, 0), (60, 4, 0), (-60, 4, 0)], [(0, 1, 2, 3)], mat((74, 40, 66), rough=.5))
    body = empty("Radio", (0, 0, .28))
    w = 5.6
    box("Case", (w, 2.1, 3.5), teal, bevel=.42, parent=body, loc=(0, 0, 1.75))
    box("Front", (w - .6, .1, 2.9), cream, bevel=.05, parent=body, loc=(0, -1.06, 1.75))
    for x in (-2.1, 2.1):
        cyl("Foot", .2, .32, brass, r2=.28, parent=body, loc=(x, -.5, -.12))
    cyl("Grille ring", 1.18, .12, brass, n=40, parent=body, loc=(-1.25, -1.12, 1.8), rot=(math.pi / 2, 0, 0))
    cyl("Grille", 1.05, .14, dark, n=40, parent=body, loc=(-1.25, -1.13, 1.8), rot=(math.pi / 2, 0, 0))
    for i in range(-3, 4):
        half = math.sqrt(1.02 ** 2 - (i * .28) ** 2)
        box("Slat", (2 * half, .08, .1), brass, parent=body, loc=(-1.25, -1.22, 1.8 + i * .28))
    box("Dial frame", (2.05, .12, 1.25), brass, bevel=.05, parent=body, loc=(1.35, -1.12, 2.4))
    box("Dial", (1.85, .1, 1.05), mat((255, 214, 120), 1), parent=body, loc=(1.35, -1.17, 2.4))
    for i in range(9):
        box("Mark", (.045, .04, .3 if i % 2 == 0 else .17), mat((110, 48, 34), 1), parent=body, loc=(.6 + i * .187, -1.24, 2.66))
    box("Scale", (1.6, .04, .045), mat((110, 48, 34), 1), parent=body, loc=(1.35, -1.24, 2.4))
    box("Needle", (.07, .05, .95), mat((236, 44, 40), 1), parent=body, loc=(1.62, -1.26, 2.4))
    for x in (.8, 1.9):
        cyl("Knob", .36, .3, dark, n=24, parent=body, loc=(x, -1.25, 1.05), rot=(math.pi / 2, 0, 0))
        cyl("Knob cap", .24, .36, brass, n=24, parent=body, loc=(x, -1.27, 1.05), rot=(math.pi / 2, 0, 0))
    rod("Antenna", (2.1, .5, 3.4), (2.9 if TALL else 4.2, .7, 5.9 if TALL else 5.6), .055, mat((226, 230, 240), rough=.3), parent=body)
    ball("Antenna tip", .13, brass, 2, parent=body, loc=(2.9 if TALL else 4.2, .7, 5.9 if TALL else 5.6))
    d = bpy.data.lights.new("Dial light", "POINT")
    d.energy, d.color, d.shadow_soft_size = 60, lin((255, 190, 90))[:3], .6
    add("Dial light", d, (1.35, -2.2, 2.2), parent=body)


# ---------------------------------------------------------------- bowling, as the alley's screens had it in 2000
def swirl(a, b, c):
    """The marbled, very shiny plastic of a bowling ball."""
    m = mat(a, 0, .12)
    m = m.copy()
    t = m.node_tree
    p = next(n for n in t.nodes if n.type == "BSDF_PRINCIPLED")
    tex, ramp, at = t.nodes.new("ShaderNodeTexNoise"), t.nodes.new("ShaderNodeValToRGB"), t.nodes.new("ShaderNodeTexCoord")
    tex.inputs["Scale"].default_value, tex.inputs["Distortion"].default_value = .9, 2.2
    e = ramp.color_ramp.elements
    e[0].position, e[0].color, e[1].position, e[1].color = .4, lin(a), .62, lin(c)
    mid = e.new(.5)
    mid.color = lin(b)
    t.links.new(at.outputs["Object"], tex.inputs["Vector"])
    t.links.new(tex.outputs[0], ramp.inputs[0])
    t.links.new(ramp.outputs[0], p.inputs["Base Color"])
    return m


def bowling_ball(parent, r):
    ball("Ball", r, swirl((60, 20, 170), (40, 110, 255), (250, 60, 200)), 4, parent=parent)
    for a, b in ((-.2, .12), (.2, .12), (0, -.3)):
        d = Vector((a, -1, b)).normalized()
        o = cyl("Hole", r * .11, r * .06, mat((10, 8, 24)), n=14, parent=parent, loc=d * r * .985)
        o.rotation_euler = d.to_track_quat("Z", "Y").to_euler()


def pin(parent, face=True):
    """3.8 tall, standing on z = 0, facing -Y."""
    shape = [(0, 0), (.5, 0), (.62, .3), (.78, .9), (.8, 1.35), (.66, 1.95), (.42, 2.5), (.33, 2.8), (.36, 3.05), (.47, 3.35), (.42, 3.65), (.22, 3.8), (0, 3.83)]
    lathe("Pin", shape, mat((226, 226, 232), rough=.25), n=20, parent=parent)
    for z, r in ((2.5, .45), (2.86, .38)):
        cyl("Stripe", r, .19, mat((232, 30, 48), rough=.3), n=20, parent=parent, loc=(0, 0, z))
    if face:
        for s in (-1, 1):
            ball("Eye", .34, mat((255, 255, 255), 1), 2, parent=parent, loc=(s * .33, -.62, 1.74), scale=(1, .5, 1.25))
            ball("Pupil", .15, mat((12, 12, 30), 1), 2, parent=parent, loc=(s * .31, -.84, 1.74), scale=(1, .4, 1))
        ball("Mouth", .27, mat((232, 30, 48), 1), 2, parent=parent, loc=(0, -.8, 1.06), scale=(1, .3, 1.15))


def strike():
    world((130, 120, 160), .75)
    light("SUN", (-3, -10, 9), (0, 0, 0), .9, (255, 236, 220))
    light("AREA", (-6, -12, 12), (0, 0, 1), 1300, (255, 244, 230), 4)
    light("AREA", (8, -4, 8), (0, 0, 1), 700, (255, 90, 210), 4)
    light("AREA", (-9, 6, 7), (0, 0, 1), 900, (60, 190, 255), 4)
    hit = 27
    alley = empty("Alley")
    box("Lane", (6.4, 70, .3), mat((230, 156, 82), rough=.25), parent=alley, loc=(0, -26, -.15))
    for i in range(-2, 3):
        box("Seam", (.07, 70, .02), mat((176, 98, 50)), parent=alley, loc=(i * 1.28, -26, .01))
    for s in (-1, 1):
        box("Gutter", (1.5, 70, .3), mat((44, 34, 92)), parent=alley, loc=(s * 3.95, -26, -.4))
        box("Neon", (.28, 70, .28), mat((60, 236, 255) if s < 0 else (255, 60, 200), 1), parent=alley, loc=(s * 4.85, -26, .1))
    for i in range(-2, 3):
        poly("Arrow", [(-.28, 0, .03), (.28, 0, .03), (0, 1.3, .03)], [(0, 1, 2)], mat((150, 40, 40), 1), parent=alley, loc=(i * 1.1, -14 - abs(i) * 1.1, 0))
    box("Pit", (13, .3, 8), mat((26, 14, 70)), parent=alley, loc=(0, 5.6, 3.6))
    box("Sign", (11, .3, 2.6), mat((255, 206, 40), 1), parent=alley, loc=(0, 2.9, 6.5))
    for i in range(9):
        star = [((.72 if k % 2 == 0 else .3) * math.sin(k * math.pi / 5), 0, (.72 if k % 2 == 0 else .3) * math.cos(k * math.pi / 5)) for k in range(10)]
        poly("Star", star, [tuple(range(10))], mat((236, 40, 90) if i % 2 else (70, 60, 230), 1), parent=alley, loc=(-5 + i * 1.25, 2.7, 6.5))
    rnd = random.Random(4)
    shot = empty("Ball spot")
    thing = empty("Rolling", parent=shot)
    bowling_ball(thing, 1.25)
    cam = camera((0, -13, 3), (0, 0, 2), 50 if TALL else 60)
    for f in range(FRAMES):
        y = -46 + (46 - 1.6) * (max(0, f - 6) / (hit - 6)) ** 1.15 if f <= hit else -1.6 + (f - hit) * 1.4
        gone = f > hit + 3
        key(shot, f, location=(.25 * math.sin(f * .2), y, 1.25), scale=[.001 if gone else 1] * 3)
        key(thing, f, rotation_euler=(-y / 1.25, 0, 0))
        key(alley, f, scale=[1 if f < hit + 4 else .001] * 3)
    for row in range(4):
        for k in range(row + 1):
            x, y = (k - row / 2) * 1.55, row * 1.15 - .4
            p = empty("Pin", (x, y, 0))
            pin(p, True)
            aimed = Vector((x * 1.5 + rnd.uniform(-1.6, 1.6), -7 - rnd.uniform(0, 5), 9 + rnd.uniform(-2, 4)))
            spin = Vector([rnd.uniform(-9, 9) for _ in range(3)])
            for f in range(FRAMES):
                if f < hit:                                   # shaking with fear, more and more
                    fear = .03 + .1 * f / hit
                    hop = abs(math.sin(f * .9 + x * 2)) * .22 * (f / hit)
                    key(p, f, location=(x + rnd.uniform(-fear, fear), y, hop), rotation_euler=(0, rnd.uniform(-fear, fear), .12 * math.sin(f * .7 + k)))
                else:
                    t = (f - hit) / 16.7
                    key(p, f, location=(x + aimed.x * t, y + aimed.y * t, max(-9, aimed.z * t - 9 * t * t) + 0), rotation_euler=spin * t)
    for f in range(FRAMES):
        if f < 12:                                            # the pins see it coming
            t = f / 11
            cam.location, look = Vector((1.1 - 1.7 * t, (-6.3 if TALL else -5.8) + 1.0 * t, 2.0)), Vector((0, 0, 2.05))
        elif f < hit + 4:                                     # riding behind the ball
            t = (f - 12) / (hit - 9)
            cam.location, look = Vector((1.2 * (1 - t), shot_y(f, hit) - 7.2, 3.6 - .4 * t)), Vector((0, shot_y(f, hit) + 9, 1.4))
        else:                                                 # and the flying pins in front of the stars
            cam.location, look = Vector((0, -17, 1.6)), Vector((0, 0, 2.4))
        aim(cam, look, .12 * math.sin(f * .3) if f < hit else 0)
        key(cam, f, location=cam.location, rotation_euler=cam.rotation_euler)


def shot_y(f, hit):
    return -46 + 44.4 * (max(0, min(f, hit) - 6) / (hit - 6)) ** 1.15


# ---------------------------------------------------------------- Frutiger Aero: glossy, wet, green and sunny
def soap(tint=(190, 240, 255), strength=1.0):
    """A bubble: clear in the middle, bright at the rim."""
    name = f"soap {tint} {strength}"
    if name in bpy.data.materials:
        return bpy.data.materials[name]
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    m.surface_render_method = "BLENDED"
    t = m.node_tree
    t.nodes.clear()
    out, mix, clear, shine, edge, power = (t.nodes.new("ShaderNode" + k) for k in ("OutputMaterial", "MixShader", "BsdfTransparent", "Emission", "LayerWeight", "Math"))
    shine.inputs["Color"].default_value = lin(tint)
    edge.inputs["Blend"].default_value = .5
    power.operation = "MULTIPLY_ADD"
    power.inputs[1].default_value, power.inputs[2].default_value = 1.15 * strength, -.12
    power.use_clamp = True
    t.links.new(edge.outputs["Facing"], power.inputs[0])
    t.links.new(power.outputs[0], mix.inputs[0])
    t.links.new(clear.outputs[0], mix.inputs[1])
    t.links.new(shine.outputs[0], mix.inputs[2])
    t.links.new(mix.outputs[0], out.inputs["Surface"])
    return m


def bubble(r, loc, parent=None, tint=(190, 240, 255)):
    """With its window reflection, turned to a camera that looks along +Y."""
    spot = empty("Bubble", loc, parent=parent)
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=4, radius=r)
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if v.co.y > .05 * r], context="VERTS")
    for f in bm.faces:
        f.smooth = True
    solid("Skin", bm, soap(tint), parent=spot)
    white = mat((255, 255, 255), 1)
    ball("Shine", r * .2, white, 2, parent=spot, loc=(-r * .42, -r * .86, r * .5), scale=(1.25, .1, .75), rot=(0, -.6, 0))
    ball("Glint", r * .08, white, 2, parent=spot, loc=(r * .45, -r * .85, -r * .45), scale=(1, .1, 1))
    return spot


def turbine(at, tall, white):
    rod("Tower", at, (at[0], at[1], at[2] + tall), tall * .022, white)
    hub = empty("Blades", (at[0], at[1] - .25, at[2] + tall))
    ball("Hub", tall * .04, white, 2, parent=hub)
    for k in range(3):
        q = k * 2 * math.pi / 3
        blade = [(-.035, 0, 0), (.05, 0, .1), (.03, 0, .5), (0, 0, .56), (-.03, 0, .3)]
        poly("Blade", [(tall * x, 0, tall * z) for x, _, z in blade], [tuple(range(5))], white, parent=hub, rot=(0, q, 0))
    return hub


def meadow_land():
    world((150, 205, 255), .5)
    light("SUN", (-12, -14, 22), (0, 0, 0), 2.5, (255, 250, 222))
    light("SUN", (10, 14, 10), (0, 0, 0), .9, (190, 255, 170))
    greens = [mat((92, 190, 24), rough=.6), mat((44, 154, 40), rough=.6), mat((122, 206, 34), rough=.6)]
    for x, y, z, r, k in ((-9, 26, -13.2, 16, 1), (12, 30, -14.4, 18, 0), (0, 12, -14.6, 15, 2), (-10, 9, -12.6, 11.5, 0)):
        ball("Hill", r, greens[k], 5, loc=(x, y, z), scale=(1.5, 1, 1))
    white = mat((255, 255, 255), rough=.4)
    blades = [turbine((-4.3, 20, 1.2), 5.2, white), turbine((5.2, 24, 1.6), 4.4, white)]
    puff = mat((255, 255, 255), .98)
    for x, y, z, k in ((-7, 48, 13, 2.2), (9, 50, 17, 2.6), (1, 54, 9.5, 1.7)):
        for dx, r in ((-1.3, .6), (-.4, .95), (.6, .8), (1.4, .5)):
            ball("Cloud", r * k, puff, 3, loc=(x + dx * k, y, z + r * .35 * k), scale=(1.1, .6, .72))
    return blades


def aero():
    blades = meadow_land()
    for i, hub in enumerate(blades):
        for f in range(FRAMES + 1):
            key(hub, f, rotation_euler=(0, f * 2 * math.pi / 3 / 16 + i, 0))
    pop, rnd = 33, random.Random(5)
    middle = empty("Radio", (0, 0, 0))
    handheld(middle)
    carrier = empty("Bubble path")
    big = bubble(3.6, (0, -1.2, 0), carrier)
    ground = -1.2 if TALL else -1.6
    for f in range(FRAMES):
        t = smooth(f / 26)
        x = (-9 if TALL else -11) * (1 - t) + .5 * math.sin(f * .19) * (1 - t)
        z = 6.2 * (1 - t) + 1.9 * t + .3 * math.sin(f * .3)
        if f < pop:
            key(middle, f, location=(x, 0, z - 2.2), rotation_euler=(.1 * math.sin(f * .21), .12 * math.sin(f * .27), -3.8 + 3.8 * t + .1 * math.sin(f * .3)), scale=[.68] * 3)
            wob = .05 * math.sin(f * .8)
            key(carrier, f, location=(x, 0, z - .35), scale=(1 + wob, 1, 1 - wob))
            top = z - 2.2
        else:
            t = f - pop
            fall = max(ground, top - .07 * t * t)
            n = t - math.sqrt(max(0, top - ground) / .07)
            hop = .5 * abs(math.sin(math.pi * n / 7)) * .45 ** (n // 7) if n > 0 else 0
            key(middle, f, location=(x if f == pop else middle.location.x, 0, fall + hop), rotation_euler=(0, .06 * math.sin(t * .5) * max(0, 1 - t / 24), .28 * math.sin(t * .2)), scale=[.68 + .22 * smooth(t / 14)] * 3)
            key(carrier, f, scale=[1.12 if t == 0 else .001] * 3)
    for k in range(10):                                       # what is left of it
        a = 2 * math.pi * k / 10
        o = ball("Drop", .17, mat((255, 255, 255), 1), 1)
        for f in range(FRAMES):
            t = f - pop
            key(o, f, location=(math.cos(a) * (3.4 + t * .45), -1.5, 1.6 + math.sin(a) * (3.4 + t * .45) - .05 * t * t), scale=[1 - t / 9 if 0 <= t < 9 else .001] * 3)
    for k in range(9):                                        # small ones, rising
        r, x = rnd.uniform(.35, .95), rnd.uniform(-5, 5) if TALL else rnd.uniform(-8, 8)
        b, base, rate = bubble(r, (0, 0, 0)), rnd.uniform(-8, 9), rnd.uniform(.1, .2)
        y = rnd.uniform(1.5, 6)
        for f in range(FRAMES):
            key(b, f, location=(x + .5 * math.sin(f * .13 + k), y, (base + rate * f + 8) % 19 - 6))
    camera((0, -20, 2.6), (0, 0, 3.0 if TALL else 2.3), 27 if TALL else 40)


def meadow():
    meadow_land()
    camera((0, -20, 2.4), (0, 0, 3.6 if TALL else 2.3), 27 if TALL else 40)
    orb = empty("Orb", (0, -1, 1.7 if TALL else .9))
    r = 2.55 if TALL else 2.35                                # the shiny button every one of these had
    ball("Glass", r, mat((22, 126, 222), rough=.15), 5, parent=orb)
    m = bpy.data.materials.new("Orb shine")
    m.use_nodes, m.surface_render_method = True, "BLENDED"
    n = next(x for x in m.node_tree.nodes if x.type == "BSDF_PRINCIPLED")
    n.inputs["Base Color"].default_value, n.inputs["Alpha"].default_value, n.inputs["Emission Color"].default_value, n.inputs["Emission Strength"].default_value = (1, 1, 1, 1), .34, (1, 1, 1, 1), .5
    ball("Top shine", r, m, 4, parent=orb, loc=(0, -r * 1.02, r * .5), scale=(.72, .02, .36))
    ball("Low light", r, mat((92, 226, 255), 1), 4, parent=orb, loc=(0, -r * .62, -r * .72), scale=(.52, .02, .1))
    white = mat((255, 255, 255), 1)
    sign = empty("Sign", (0, -r * 1.12, -.35), parent=orb)
    rod("Pole", (0, 0, -1.0), (0, 0, .45), .13, white, parent=sign)
    ball("Pole top", .27, white, 3, parent=sign, loc=(0, 0, .5))
    for q in (.7, 1.15):
        for arc in ((-44, 44), (136, 224)):
            ring("Wave", q, .2, white, arc, parent=sign, loc=(0, 0, .5))
    for x, y, z, q in (((-3.6, -2, 5.6, .8), (3.5, 0, 6.6, 1.1), (3.4, -3, .2, .62), (-3.5, -3, -.3, .5), (1.8, 0, 8.8, .55)) if TALL else ((-5.6, -2, 4.4, .9), (5.6, 0, 5, 1.2), (4.7, -3, .6, .7), (-4.4, -3, -.4, .55), (3.4, 0, 6.6, .45))):
        bubble(q, (x, y, z))
    rnd = random.Random(3)
    blade = [mat((150, 228, 50), 0), mat((96, 200, 36), 0)]
    for i in range(170):                                      # grass at your feet
        x, h, lean = rnd.uniform(-7, 7), rnd.uniform(.5, 1.7), rnd.uniform(-.4, .4)
        poly("Grass", [(-.09, 0, 0), (.09, 0, 0), (lean * .4 + .05, 0, h * .6), (lean, 0, h)], [(0, 1, 2, 3)], blade[i % 2], loc=(x, -4 + rnd.uniform(-1, 1), -2.1 if TALL else -2.9))


def fish(at, size, turn, colors):
    f = empty("Fish", at, (0, 0, turn))
    f.scale = [size] * 3
    body, fin, white = mat(colors[0], rough=.25), mat(colors[1], rough=.4), mat((250, 252, 255), rough=.3)
    ball("Body", 1, body, 4, parent=f, scale=(1.15, .42, .74))
    for x, w in ((-.5, .13), (.3, .15)):
        k = math.sqrt(1 - (x / 1.15) ** 2) * 1.03
        cyl("Band", 1, w, white, n=32, parent=f, loc=(x, 0, 0), rot=(0, math.pi / 2, 0), scale=(.74 * k, .43 * k, 1))
    poly("Tail", [(.95, 0, 0), (1.75, 0, .62), (1.55, 0, 0), (1.75, 0, -.62)], [(0, 1, 2, 3)], fin, parent=f)
    poly("Top fin", [(-.45, 0, .62), (.0, 0, 1.12), (.72, 0, .86), (.6, 0, .5)], [(0, 1, 2, 3)], fin, parent=f)
    poly("Low fin", [(-.1, 0, -.68), (.42, 0, -1.08), (.6, 0, -.48)], [(0, 1, 2)], fin, parent=f)
    ball("Eye", .17, mat((255, 255, 255), 1), 2, parent=f, loc=(-.76, -.3, .16))
    ball("Pupil", .1, mat((10, 14, 40), 1), 2, parent=f, loc=(-.82, -.43, .16))


def aquarium():
    world((90, 190, 250), .9)
    camera((0, -20, 1.5), (0, 0, 1.9 if TALL else 1.3), 27 if TALL else 40)
    light("SUN", (-6, -10, 20), (0, 0, 0), 3.2, (240, 255, 250))
    light("SUN", (8, 6, -6), (0, 0, 0), 1.0, (60, 160, 255))
    rnd = random.Random(7)
    bm = bmesh.new()
    bmesh.ops.create_grid(bm, x_segments=50, y_segments=30, size=1)
    for v in bm.verts:
        v.co = Vector((v.co.x * 16, v.co.y * 9, .35 * noise.noise(Vector((v.co.x * 5, v.co.y * 4, 0)))))
    for q in bm.faces:
        q.smooth = True
    floor = -3.9 if TALL else -2.9
    solid("Sand", bm, mat((226, 190, 120), rough=.9), loc=(0, 3, floor))
    for x, y, h, c in ((-3.7, 1.5, 6.2, 0), (-3.0, 3, 4.4, 1), (3.7, 2, 5.2, 1), (4.3, 3.5, 7.0, 0), (2.9, 1, 2.8, 0)) if TALL else ((-6.6, 1.5, 5.6, 0), (-5.7, 3, 4.0, 1), (6.2, 2, 4.4, 1), (7.1, 3.5, 6, 0), (5.2, 1, 2.6, 0)):
        pts = []                                              # weed
        for i in range(13):
            t = i / 12
            mid, half = .5 * math.sin(t * 7 + x), .3 * (1 - t) ** .6 + .02
            pts += [(mid - half, 0, h * t), (mid + half, 0, h * t)]
        poly("Weed", pts, [(2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2) for i in range(12)], mat(((60, 206, 72), (24, 166, 96))[c], rough=.4), loc=(x, y, floor))
    for x, y, r, c in ((-2.4, .5, .5, (255, 110, 150)), (-1.7, 0, .34, (255, 160, 80)), (2.0, .2, .42, (190, 110, 240)), (.4, 1, .3, (255, 110, 150))):
        ball("Coral", r, mat(c, rough=.35), 3, loc=(x, y, floor + r * .5))
    orange, blue, yellow = ((255, 120, 20), (255, 164, 40)), ((30, 90, 235), (255, 214, 40)), ((255, 214, 36), (250, 250, 255))
    fish((-.2, -1, .9 if TALL else .4), 1.75, .32, orange)
    fish((2.3, 3, 3.5) if TALL else (4.5, 2, 2.4), .82, math.pi - .4, blue)
    fish((-2.6, 2, -1.5) if TALL else (-4.7, 1, -.9), .72, math.pi + .3, yellow)
    fish((2.9, 1, -1.9) if TALL else (4.6, 0, -1.2), .55, .2, blue)
    for i in range(16):
        r = rnd.choice((.16, .22, .32, .5, .7))
        x, z = rnd.uniform(-4, 4) if TALL else rnd.uniform(-6.6, 6.6), rnd.uniform(floor + 1, 6.4)
        near = abs(x) < 3.4 and -1 < z < 3
        bubble(r, (x, 4 if near else rnd.uniform(-3, 3), z), tint=(215, 250, 255))


# ---------------------------------------------------------------- the second batch
def pipes():
    """The screensaver everyone left running."""
    world((120, 124, 140), .55)
    light("SUN", (-10, -14, 16), (0, 0, 0), 3.4)
    light("SUN", (14, -4, -4), (0, 0, 0), .8, (170, 190, 255))
    rnd, cell, r = random.Random(21), 2.2, .6
    nx, ny, nz = (3, 2, 4) if TALL else (4, 2, 3)
    used, turn = set(), empty("Pipes")
    colors = [(226, 40, 44), (40, 190, 70), (50, 100, 240), (246, 196, 36), (40, 200, 214)]
    at_frame = 0
    for p, color in enumerate(colors):
        m = mat(color, 0, .22)
        here = None
        for _ in range(200):
            spot = Vector((rnd.randint(-nx, nx), rnd.randint(-ny, ny), rnd.randint(-nz, nz)))
            if tuple(spot) not in used:
                here = spot
                break
        used.add(tuple(here))
        start, heading = p * 5, None
        ball_at = lambda v, f, size: (lambda o: [key(o, g, scale=[.001 if g < f else 1] * 3) for g in (0, max(0, f - 1), f)])(ball("Joint", size, m, 3, parent=turn, loc=v * cell))
        ball_at(here, start, r * 1.45)
        for step in range(24):
            ways = [Vector(d) for d in ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1))]
            ways = [d for d in ways if tuple(here + d) not in used and abs((here + d).x) <= nx and abs((here + d).y) <= ny and abs((here + d).z) <= nz]
            if not ways:
                break
            way = heading if heading in ways and rnd.random() < .5 else rnd.choice(ways)
            f = start + step * 2
            o = cyl("Pipe", r, cell, m, n=16, parent=turn)
            for v in o.data.vertices:                         # it grows from its foot
                v.co.z += cell / 2
            o.rotation_euler = way.to_track_quat("Z", "Y").to_euler()
            for g, k in ((0, .001), (f, .001), (f + 1, .5), (f + 2, 1)):
                key(o, g, location=here * cell, scale=(1 if k > .01 else .001, 1 if k > .01 else .001, k))
            if heading is not None and way != heading:
                ball_at(here, f, r * (1.45 if rnd.random() < .3 else 1.04))
            here, heading = here + way, way
            used.add(tuple(here))
        ball_at(here, start + (step + 1) * 2, r * 1.45)
    for f in range(FRAMES):
        key(turn, f, rotation_euler=(.12, 0, -.5 + f * .012))
    camera((0, -34, 3), (0, 0, 0), 31 if TALL else 38)


def turkey():
    """Three strikes in a row."""
    world((120, 100, 160), .7)
    light("AREA", (-6, -10, 10), (0, 0, 3), 1500, (255, 236, 210), 4)
    light("AREA", (8, -5, 7), (0, 0, 3), 900, (255, 80, 200), 4)
    light("AREA", (0, 8, 7), (0, 0, 3), 900, (80, 190, 255), 4)
    bird = empty("Turkey")
    brown, dark, skin, red, gold = mat((148, 84, 44)), mat((92, 48, 34)), mat((120, 160, 222)), mat((232, 34, 44)), mat((255, 180, 30))
    ball("Body", 1.35, brown, 4, parent=bird, loc=(0, .1, 2.3), scale=(1, 1.05, 1.08))
    ball("Chest", 1.1, dark, 4, parent=bird, loc=(0, -.42, 2.15), scale=(.86, .8, .98))
    tail = empty("Tail", (0, 1.0, 2.3), parent=bird)
    rings = [(4.0, (232, 40, 60)), (3.35, (255, 170, 30)), (2.7, (60, 190, 90)), (2.05, (60, 110, 240))]
    for k in range(9):
        a = math.radians(-88 + k * 22)
        for j, (long, color) in enumerate(rings):
            pts = [(-.12 * long / 4, 0, 0), (.12 * long / 4, 0, 0), (.2 * long, 0, long * .72), (.15 * long, 0, long * .93), (0, 0, long), (-.15 * long, 0, long * .93), (-.2 * long, 0, long * .72)]
            poly("Feather", pts, [tuple(range(7))], mat(color, rough=.7), parent=tail, loc=(0, -.05 * j + .02 * (k % 2), 0), rot=(0, a, 0))
    neck = empty("Neck", (0, -.7, 3.0), parent=bird)
    rod("Throat", (0, 0, -.2), (0, -.25, 1.25), .3, skin, 14, neck)
    ball("Head", .52, skin, 3, parent=neck, loc=(0, -.32, 1.55))
    cyl("Beak", .2, .55, gold, r2=.02, n=10, parent=neck, loc=(0, -.98, 1.48), rot=(math.pi / 2, 0, 0))
    ball("Wattle", .2, red, 2, parent=neck, loc=(.05, -.86, 1.06), scale=(.8, .6, 1.7))
    for s in (-1, 1):
        ball("Eye", .23, mat((255, 255, 255), 1), 2, parent=neck, loc=(s * .24, -.72, 1.74), scale=(1, .5, 1.1))
        ball("Pupil", .11, mat((12, 12, 30), 1), 2, parent=neck, loc=(s * .22, -.86, 1.74), scale=(1, .4, 1))
    wings, legs = [], []
    for s in (-1, 1):
        w = empty("Wing", (s * 1.15, 0, 2.75), parent=bird)
        ball("Wing feathers", .8, dark, 3, parent=w, loc=(s * .28, -.05, -.55), scale=(.36, .8, 1.05))
        wings.append((s, w))
        g = empty("Leg", (s * .55, 0, 1.15), parent=bird)
        rod("Shin", (0, 0, 0), (0, 0, -1.05), .1, gold, 8, g)
        for t in (-.32, 0, .32):
            rod("Toe", (0, 0, -1.08), (t, -.55, -1.1), .09, gold, 6, g)
        legs.append((s, g))
    floor = [mat(c, 1) for c in ((236, 40, 140), (70, 60, 230), (40, 200, 240), (255, 200, 40))]
    dim = [mat(tuple(v // 3 for v in c), 1) for c in ((236, 40, 140), (70, 60, 230), (40, 200, 240), (255, 200, 40))]
    for x in range(-4, 5):                                    # the dance floor, tiles going on and off with the beat
        for y in range(-3, 5):
            i = (x * 3 + y * 5) % 4
            box("Tile", (1.8, 1.8, .1), dim[i], loc=(x * 1.9, y * 1.9, -.07))
            on = box("Tile light", (1.8, 1.8, .1), floor[i], loc=(x * 1.9, y * 1.9, -.03))
            for f in range(0, FRAMES, 4):
                lit = (x * 7 + y * 3 + f // 4 * 5) % 4 < 2
                for g in (f, f + 3):
                    key(on, g, scale=[1 if lit else .001] * 3)
    disco = empty("Mirror ball", (0, 1.5, 10.2 if TALL else 8.4))
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=16, v_segments=10, radius=1.25)
    for i, q in enumerate(bm.faces):
        q.material_index = (i * 7 + i // 5) % 3
    solid("Mirrors", bm, [mat((250, 252, 255), 1), mat((130, 150, 220), 1), mat((236, 120, 220), 1)], parent=disco)
    rod("Wire", (0, 1.5, 9), (0, 1.5, 20), .05, mat((190, 190, 210)))
    for f in range(FRAMES):
        beat = f * 2 * math.pi / 16                           # 16 frames to a pair of steps
        spin = 2 * math.pi * smooth((f - 24) / 9)
        key(disco, f, rotation_euler=(0, 0, f * .1))
        key(bird, f, location=(.5 * math.sin(beat), 0, .5 * abs(math.sin(beat))), rotation_euler=(0, .16 * math.sin(beat), spin + .22 * math.sin(beat)))
        key(tail, f, rotation_euler=(.12, .16 * math.sin(beat * 2), 0), scale=[.86 + .14 * abs(math.sin(beat))] * 3)
        key(neck, f, location=(0, -.7 - .28 * math.sin(beat * 2), 3.0), rotation_euler=(.1 * math.sin(beat * 2), -.16 * math.sin(beat), 0))
        for s, w in wings:
            key(w, f, rotation_euler=(0, -s * (.35 + .8 * abs(math.sin(beat + (0 if s > 0 else .9)))), 0))
        for s, g in legs:
            key(g, f, rotation_euler=(.5 * max(0, s * math.sin(beat)), 0, 0))
    camera((0, -20, 4.6), (0, 0, 4.0 if TALL else 3.5), 27 if TALL else 40)


def dolphin():
    world((150, 215, 255), .75)
    light("SUN", (-12, -10, 18), (0, 0, 0), 3.0, (255, 252, 230))
    light("SUN", (10, -6, 3), (0, 0, 0), .8, (120, 220, 255))
    fish = empty("Dolphin")
    blue, pale = mat((22, 62, 160), rough=.18), mat((226, 244, 255), rough=.25)
    shape = [(-3.1, .02, .12), (-2.75, .13, .1), (-2.3, .2, .06), (-2.0, .46, 0), (-1.5, .66, 0), (-.7, .82, 0), (.2, .8, .03), (1.1, .56, .1), (1.9, .3, .14), (2.6, .14, .1), (2.9, .05, .06)]
    n, verts = 20, []
    for x, rad, z in shape:                                   # along X, nose at -X, back curved
        bend = -.075 * x * x
        verts += [(x, rad * .86 * math.cos(2 * math.pi * i / n), z + bend + rad * math.sin(2 * math.pi * i / n)) for i in range(n)]
    faces = [(j * n + i, j * n + (i + 1) % n, (j + 1) * n + (i + 1) % n, (j + 1) * n + i) for j in range(len(shape) - 1) for i in range(n)]
    body = poly("Body", verts, faces, [blue, pale], parent=fish)
    for q in body.data.polygons:
        q.use_smooth = True
        q.material_index = 1 if q.index % n in range(12, 18) else 0
    fin = lambda name, pts, **where: poly(name, [(x, d, z) for d in (-.05, .05) for x, z in pts],
                                          [tuple(range(len(pts))), tuple(range(len(pts), 2 * len(pts)))] + [(i, (i + 1) % len(pts), len(pts) + (i + 1) % len(pts), len(pts) + i) for i in range(len(pts))], blue, parent=fish, **where)
    fin("Back fin", [(-.5, .72), (.35, 1.75), (.62, 1.65), (.5, .72)])
    fin("Near flipper", [(-1.2, 0), (-.2, -1.25), (.1, -1.15), (-.5, .05)], loc=(0, -.5, -.42), rot=(-.6, 0, 0))
    fin("Far flipper", [(-1.2, 0), (-.2, -1.25), (.1, -1.15), (-.5, .05)], loc=(0, .5, -.42), rot=(.6, 0, 0))
    poly("Tail", [(2.7, 0, -.5), (3.75, -1.05, -1.0), (3.4, 0, -.82), (3.75, 1.05, -1.0), (2.7, .1, -.42), (3.4, .1, -.74)], [(0, 1, 2), (0, 2, 3), (4, 5, 1), (4, 3, 5)], blue, parent=fish)
    ball("Eye", .1, mat((10, 16, 44), 1), 2, parent=fish, loc=(-1.86, -.4, -.12))
    ball("Glint", .035, mat((255, 255, 255), 1), 1, parent=fish, loc=(-1.9, -.49, -.07))
    size = 1.4 if TALL else 1.35
    first, again, leap = 1, 32, 28                            # it leaps twice, every 32 frames
    sea = -2.4 if TALL else -2.0
    x0, x1 = (6.4, -5.0) if TALL else (8.2, -6.4)
    path = lambda t: Vector((x0 + (x1 - x0) * t, 0, sea - 2.8 + (4 * t * (1 - t)) * (6.9 if TALL else 6.3)))
    for f in range(FRAMES):
        t = ((f - first) % again) / leap if f >= first else -1
        a, b = path(t), path(t + .02)
        key(fish, f, location=a, rotation_euler=(0, math.atan2((b - a).z, -(b - a).x), 0), scale=[size if 0 <= t <= 1 else .001] * 3)
    # The sea: two sheets of low, shiny waves sliding past each other.
    for k, (color, high, speed, up) in enumerate((((16, 128, 214), .5, 1, 0), ((60, 196, 240), .5, -1, -.09))):
        xs, ys, period = range(0, 97), range(0, 56), 16
        wave = lambda x, y: high * (noise.noise(Vector((2.2 * math.cos(2 * math.pi * x / period), 2.2 * math.sin(2 * math.pi * x / period), y * .42 + k * 9))) + .3 * math.sin(2 * math.pi * x / period * 3 + y))
        verts = [(x - 48, y * .9 - 15, wave(x, y)) for y in ys for x in xs]
        w = len(xs)
        o = poly("Sea", verts, [(j * w + i, j * w + i + 1, (j + 1) * w + i + 1, (j + 1) * w + i) for j in range(len(ys) - 1) for i in range(w - 1)], mat(color, rough=.12), loc=(0, 0, sea + up))
        for q in o.data.polygons:
            q.use_smooth = True
        for f in range(FRAMES + 1):
            key(o, f, location=(speed * period * f / FRAMES, 0, sea + up + .1 * math.sin(f * .2 + k)))
    rnd, white, drop = random.Random(4), mat((255, 255, 255), 1), mat((160, 232, 255), 1)
    zs = (sea - (sea - 2.8)) / (4 * (6.9 if TALL else 6.3))
    t0 = .5 - math.sqrt(max(0, .25 - zs))
    for when, x in [(first + k * again + leap * t, path(t).x) for k in (0, 1) for t in (t0, 1 - t0)]:   # out it comes, and in again
        for _ in range(26):
            vx, vz, y, size2 = rnd.gauss(0, .13), rnd.uniform(.2, .72), rnd.uniform(-1, .8), rnd.uniform(.09, .26)
            o = ball("Splash", size2, rnd.choice((white, drop)), 1)
            start = when + rnd.uniform(-1, 3)
            for f in range(FRAMES):
                t = f - start
                z = sea + vz * t - .034 * t * t
                key(o, f, location=(x + rnd.uniform(-.02, .02) + vx * t, y, z), scale=[1 if t >= 0 and z > sea - .4 else .001] * 3)
    for x, z, k in ((-3.6, 5.6, .8), (3.2, 7.2, 1.0)) if TALL else ((-7, 4.2, 1.0), (6.4, 5.0, 1.2)):
        for dx, r in ((-1.3, .6), (-.4, .95), (.6, .8), (1.4, .5)):
            ball("Cloud", r * k, mat((255, 255, 255), .98), 3, loc=(x + dx * k, 26, z + r * .35 * k), scale=(1.1, .6, .72))
    for k in range(6):
        b, x, y, rate, r = bubble(rnd.uniform(.3, .7), (0, 0, 0)), rnd.uniform(-5, 5), rnd.uniform(-3, 3), rnd.uniform(.08, .15), rnd.uniform(0, 12)
        for f in range(FRAMES):
            key(b, f, location=(x + .4 * math.sin(f * .12 + k), y, sea + (r + rate * f) % 12))
    camera((0, -20, 1.0), (0, 0, 1.6 if TALL else 1.2), 27 if TALL else 40)


def warp():
    """Down the chrome tunnel, as every website intro went."""
    world((60, 90, 170), .5)
    n, gap = 26, 5.0
    bend = lambda y: Vector((1.7 * math.sin(y * .05), y, 1.3 * math.sin(y * .037 + 1)))
    glow = [mat((70, 236, 255), 1), mat((255, 150, 40), 1), mat((150, 120, 255), 1)]
    chrome = mat((176, 192, 226), 0, .2, .55)
    for i in range(n):
        spot = empty("Gate", bend(6 + i * gap))
        ahead = bend(6 + i * gap + .5) - bend(6 + i * gap)
        spot.rotation_mode = "XYZ"
        base = ahead.to_track_quat("Y", "Z").to_euler()
        turn = empty("Turning", parent=spot)
        spot.rotation_euler = base
        for q in range(8):                                    # eight chrome plates with a strip of light inside
            a = q * math.pi / 4
            box("Plate", (1.9, 1.2, .34), chrome, bevel=.06, parent=turn, loc=(3.0 * math.sin(a), 0, 3.0 * math.cos(a)), rot=(0, a, 0))
            if q % 2 == i % 2:
                box("Light", (1.3, .5, .1), glow[i % 3], parent=turn, loc=(2.78 * math.sin(a), 0, 2.78 * math.cos(a)), rot=(0, a, 0))
        for f in range(0, FRAMES, 3):
            key(turn, f, rotation_euler=(0, (.05 if i % 2 else -.05) * f + i * .2, 0))
    lamp = light("POINT", (0, 0, 0), (0, 1, 0), 900, (200, 230, 255))
    cam = camera((0, 0, 0), (0, 5, 0), 74 if TALL else 84)
    for f in range(FRAMES):
        go = min(f, 46) / 46
        y = -2 + (n * gap + 6) * (.35 * go + .65 * go ** 2.4)
        cam.location = bend(y)
        aim(cam, bend(y + 7), .5 * math.sin(f * .07))
        key(cam, f, location=cam.location, rotation_euler=cam.rotation_euler)
        key(lamp, f, location=bend(y + 3))


def eco_city():
    world((160, 215, 255), .6)
    camera((0, -24, 4.6), (0, 0, 5.0 if TALL else 3.4), 27 if TALL else 40)
    light("SUN", (-12, -14, 18), (0, 0, 0), 2.7, (255, 250, 226))
    light("SUN", (12, 4, 8), (0, 0, 0), .8, (150, 230, 255))
    white, green = mat((244, 250, 255), rough=.3), mat((104, 200, 40), rough=.6)
    glass = [mat((60, 170, 236), rough=.12), mat((40, 190, 190), rough=.12), mat((110, 200, 250), rough=.12)]
    ball("Hill", 16, green, 5, loc=(0, 6, -15.7), scale=(2.0, 1, 1))
    ball("Hill", 14, mat((60, 170, 50), rough=.6), 5, loc=(9, 1, -14.6), scale=(1.3, .8, 1))
    ball("Hill", 13, mat((140, 214, 50), rough=.6), 5, loc=(-8, 0, -13.6), scale=(1.4, .8, 1))
    for x, y, r, h, g in ((-2.8, 5, 1.05, 7.6, 0), (0, 7, 1.3, 10.2, 2), (2.7, 5, 1.0, 6.4, 1), (-5.2, 8, 1.0, 5.4, 1), (5.2, 8, 1.05, 8.2, 0)) + (() if TALL else ((-8.0, 9, 1.2, 7.4, 2), (8.0, 9, 1.0, 5.8, 1))):
        k = .74 if not TALL else 1                            # towers like perfume bottles, with white floors
        h *= k
        waist = lambda t: r * (1 - .22 * math.sin(math.pi * t) - .3 * t ** 3)
        lathe("Tower", [(waist(i / 16), h * i / 16) for i in range(17)] + [(waist(1) * .7, h + .4), (0, h + .6)], glass[g], n=28, loc=(x, y, 0))
        for i in range(1, int(h / .62)):
            t = i * .62 / h
            lathe("Floor", [(waist(t) + .05, h * t - .05), (waist(t) + .05, h * t + .05)], white, n=28, loc=(x, y, 0))
        rod("Spire", (x, y, h + .5), (x, y, h + 1.6), .05, white)
    for x, y, r in ((-1.6, -1.0, 1.35), (2.2, -.6, 1.05)):     # greenhouse domes
        ball("Garden", r * .5, mat((50, 160, 60)), 2, loc=(x, y, .45))
        ball("Garden", r * .4, mat((120, 210, 60)), 2, loc=(x + r * .35, y - .2, .35))
        bubble(r, (x, y - .1, .55))
        lathe("Rim", [(r * 1.0, .3), (r * 1.06, .3), (r * 1.06, .5), (r * 1.0, .5)], white, n=32, loc=(x, y, -.1))
    pts = [(-13 + i, 2.4, 2.0 + .5 * math.sin(i * .35)) for i in range(27)]    # a monorail
    for a, b in zip(pts, pts[1:]):
        rod("Rail", a, b, .09, white)
    for i in range(1, 26, 4):
        rod("Post", (pts[i][0], 2.4, -1), pts[i], .08, white)
    for i in range(3):
        x = -1.9 + i * 1.5
        z = 2.35 + .5 * math.sin((x + 13) * .35)
        box("Carriage", (1.42, .5, .5), white, bevel=.18, loc=(x, 2.4, z))
        box("Windows", (1.1, .04, .18), mat((20, 90, 190), 1), loc=(x, 2.13, z + .06))
    for x, y, tall in ((-4.6, -1.4, 1.5), (-3.7, -2.0, 1.1), (4.4, -1.6, 1.6), (3.7, -2.2, 1.0), (.4, -2.2, .9)):
        cyl("Trunk", .07, tall * .5, mat((130, 90, 60)), n=6, loc=(x, y, tall * .2))
        ball("Crown", tall * .36, mat((70, 180, 50)), 3, loc=(x, y, tall * .7))
    for x, z, r in (((-3.9, 9.8, .7), (3.8, 11.2, .95), (4.2, 3.0, .5)) if TALL else ((-7.6, 8.0, .9), (6.6, 8.2, .7), (4.6, 1.4, .5))):
        bubble(r, (x, -4, z))


def arcade_cabinet():
    world((60, 40, 110), .45)
    if TALL:
        camera((-5.4, -13, 4.9), (0, 0, 4.35), 33)
    else:
        camera((-8.2, -12.6, 4.7), (-2.4, 0, 3.4), 42)
    light("AREA", (-7, -5, 9), (0, 0, 3), 700, (255, 90, 200), 3)
    light("AREA", (6, -7, 8), (0, 0, 3), 800, (90, 190, 255), 3)
    poly("Floor", [(-30, -20, 0), (30, -20, 0), (30, 4, 0), (-30, 4, 0)], [(0, 1, 2, 3)], mat((56, 34, 100), rough=.35))
    rnd = random.Random(3)                                    # that carpet
    for _ in range(70):
        x, y, c = rnd.uniform(-9, 9), rnd.uniform(-7, 3.6), rnd.choice(((60, 230, 240), (255, 70, 180), (255, 210, 50), (120, 90, 255)))
        if rnd.random() < .5:
            ring("Squiggle", .28, .09, mat(c, 1), (0, rnd.uniform(150, 260)), 10, loc=(x, y, .02), rot=(math.pi / 2, 0, rnd.uniform(0, 6)))
        else:
            poly("Confetti", [(0, 0, 0), (.34, .06, 0), (.12, .34, 0)], [(0, 1, 2)], mat(c, 1), loc=(x, y, .02), rot=(0, 0, rnd.uniform(0, 6)))
    side = [(-1.5, 0), (1.3, 0), (1.3, 7.0), (-.9, 7.0), (-1.25, 6.7), (-1.05, 5.95), (-.35, 5.6), (-.75, 3.6), (-1.75, 3.2), (-1.75, 2.85), (-1.4, 2.6)]
    m = len(side)
    case, trim, black = mat((44, 40, 150), rough=.35), mat((255, 62, 160), 1), mat((16, 16, 30), rough=.4)
    for s in (-1, 1):
        poly("Side", [(s * 1.55 + d, y, z) for d in (-.09, .09) for y, z in side], [tuple(range(m)), tuple(range(m, 2 * m))] + [(i, (i + 1) % m, m + (i + 1) % m, m + i) for i in range(m)], case)
        for (a, b), (c, d) in zip(side[2:], side[3:]):
            rod("Edge", (s * 1.55, a, b), (s * 1.55, c, d), .075, trim, 6)
        poly("Stripe", [(s * 1.655, -.9, .8), (s * 1.655, .9, 2.8), (s * 1.655, .9, 3.6), (s * 1.655, -.9, 1.6)], [(0, 1, 2, 3)], mat((60, 226, 250), 1))
        poly("Stripe", [(s * 1.655, -.9, 1.9), (s * 1.655, .9, 3.9), (s * 1.655, .9, 4.4), (s * 1.655, -.9, 2.4)], [(0, 1, 2, 3)], mat((255, 206, 50), 1))
    panel = lambda name, i, j, mm, inset=0: poly(name, [(-1.46, side[i][0], side[i][1]), (1.46, side[i][0], side[i][1]), (1.46, side[j][0], side[j][1]), (-1.46, side[j][0], side[j][1])], [(0, 1, 2, 3)], mm)
    panel("Front", 0, 10, black); panel("Lip", 10, 9, black); panel("Shelf", 8, 7, mat((60, 62, 90))); panel("Screen back", 7, 6, black); panel("Under sign", 6, 5, black); panel("Top", 3, 2, case)
    panel("Sign", 5, 4, mat((255, 214, 60), 1))
    for i, c in enumerate(((236, 40, 90), (60, 60, 230), (236, 40, 90), (60, 60, 230), (236, 40, 90))):
        box("Sign block", (.34, .05, .4), mat(c, 1), loc=(-1.0 + i * .5, -1.2, 6.32), rot=(.26, 0, 0))
    up = Vector((0, .4, 2.0)).normalized()                    # the picture on the tube
    out = Vector((0, -2.0, .4)).normalized()
    spot = lambda x, v, lift=.05: Vector((x, -.75, 3.6)) + up * v + out * lift
    quad = lambda x, v, w, h, c, lift: poly("Pixel", [spot(x - w / 2, v - h / 2, lift), spot(x + w / 2, v - h / 2, lift), spot(x + w / 2, v + h / 2, lift), spot(x - w / 2, v + h / 2, lift)], [(0, 1, 2, 3)], mat(c, 1))
    quad(0, 1.02, 2.5, 1.7, (14, 20, 66), .04)
    for r in range(3):
        for c in range(5):
            x, v, col = -.9 + c * .45, 1.62 - r * .3, ((255, 80, 170), (90, 240, 130), (255, 214, 60))[r]
            quad(x, v, .28, .13, col, .06); quad(x - .1, v - .09, .07, .08, col, .06); quad(x + .1, v - .09, .07, .08, col, .06)
    quad(.18, .34, .4, .1, (90, 230, 255), .06); quad(.18, .43, .1, .1, (90, 230, 255), .06); quad(.18, .66, .05, .2, (255, 255, 255), .06)
    rod("Stick", (-.8, -1.25, 3.4), (-.8, -1.35, 3.95), .06, mat((200, 206, 220)))
    ball("Stick top", .19, mat((236, 34, 48), rough=.2), 3, loc=(-.8, -1.36, 4.0))
    for i, c in enumerate(((255, 210, 50), (70, 220, 110), (80, 160, 255))):
        cyl("Button", .15, .16, mat(c, 1), n=16, loc=(.2 + i * .42, -1.28, 3.46), rot=(-.38, 0, 0))
    box("Coin door", (1.2, .06, 1.1), mat((70, 72, 96)), loc=(0, -1.5, 1.2))
    for x in (-.25, .25):
        box("Coin slot", (.22, .05, .34), mat((255, 90, 40), 1), loc=(x, -1.55, 1.3))
    d = bpy.data.lights.new("Screen glow", "POINT")
    d.energy, d.color, d.shadow_soft_size = 90, lin((120, 150, 255))[:3], .8
    add("Screen glow", d, (0, -2.6, 4.6))


def submarine():
    world((130, 170, 210), .5)
    camera((-3.4, -15, 1.2), (.3, 0, .5 if TALL else .3), 33 if TALL else 45)
    light("SUN", (-6, -10, 13), (0, 0, 0), 4.2, (255, 250, 236))
    light("SUN", (6, -4, -8), (0, 0, 0), 1.2, (255, 190, 150))
    yellow, orange, steel, dark = mat((255, 206, 20), rough=.3), mat((255, 92, 26), rough=.35), mat((190, 200, 216), rough=.35), mat((26, 34, 60), rough=.4)
    boat = empty("Submarine", (0, 0, .5), (0, .06, -.12))
    lathe("Hull", [(0, -3.0), (.5, -2.9), (.95, -2.5), (1.25, -1.8), (1.35, -.8), (1.35, .8), (1.2, 1.8), (.8, 2.7), (.35, 3.3), (0, 3.45)], yellow, n=36, parent=boat, rot=(0, math.pi / 2, 0))
    for x in (-1.75, 1.75):
        cyl("Band", 1.3, .16, orange, n=36, parent=boat, loc=(x, 0, 0), rot=(0, math.pi / 2, 0))
    box("Tower", (1.7, .95, 1.15), yellow, bevel=.3, parent=boat, loc=(-.1, 0, 1.65))
    box("Tower top", (1.8, 1.05, .16), orange, bevel=.06, parent=boat, loc=(-.1, 0, 2.2))
    rod("Periscope", (.2, 0, 2.2), (.2, 0, 3.35), .1, steel, parent=boat)
    rod("Periscope eye", (.25, 0, 3.32), (-.35, 0, 3.32), .13, steel, parent=boat)
    ball("Lens", .1, mat((120, 240, 255), 1), 2, parent=boat, loc=(-.38, 0, 3.32))
    rod("Aerial", (-.6, 0, 2.2), (-.6, 0, 3.9), .035, steel, parent=boat)
    ball("Aerial lamp", .09, mat((255, 70, 60), 1), 2, parent=boat, loc=(-.6, 0, 3.92))
    for x in (-1.0, .2, 1.4):
        y = -1.33
        cyl("Porthole rim", .4, .14, steel, n=24, parent=boat, loc=(x - .1, y, .12), rot=(math.pi / 2, 0, 0))
        cyl("Porthole", .29, .18, mat((255, 236, 150), 1), n=24, parent=boat, loc=(x - .1, y - .01, .12), rot=(math.pi / 2, 0, 0))
    for a in range(4):
        q = a * math.pi / 2 + .4
        box("Blade", (.12, .34, .95), orange, parent=boat, loc=(3.5, .5 * math.sin(q), .5 * math.cos(q)), rot=(-q, 0, .4))
        box("Tail fin", (.9, .1, .9), orange, bevel=.04, parent=boat, loc=(2.75, .95 * math.sin(a * math.pi / 2), .95 * math.cos(a * math.pi / 2)), rot=(-a * math.pi / 2, 0, 0))
    cyl("Lamp", .26, .3, steel, n=16, parent=boat, loc=(-2.75, -.2, -.75), rot=(0, math.pi / 2, 0))
    ball("Lamp glass", .22, mat((255, 250, 210), 1), 3, parent=boat, loc=(-2.92, -.2, -.75))
    m = soap((255, 250, 190), .5).copy()                      # its beam
    m.node_tree.nodes["Math"].inputs[1].default_value, m.node_tree.nodes["Math"].inputs[2].default_value = 0, .26
    cyl("Beam", .22, 5.6, m, r2=1.5, n=24, parent=boat, loc=(-5.6, -.2, -1.35), rot=(0, -math.pi / 2 - .2, 0))
    rnd, floor = random.Random(9), -3.6 if TALL else -2.6
    bm = bmesh.new()
    bmesh.ops.create_grid(bm, x_segments=60, y_segments=40, size=1)
    for v in bm.verts:
        v.co = Vector((v.co.x * 22, v.co.y * 16, .9 * noise.noise(Vector((v.co.x * 6, v.co.y * 5, 2)))))
    solid("Seabed", bm, mat((36, 84, 140), rough=1), loc=(0, 8, floor))
    for _ in range(16):
        x, y = rnd.uniform(-9, 9), rnd.uniform(-3, 9)
        ball("Rock", rnd.uniform(.25, .9), mat((30, 62, 116), rough=1), 1, False, loc=(x, y, floor), scale=(1.3, 1, .9))
    for i in range(12):
        bubble(rnd.uniform(.1, .32), (4.0 + rnd.uniform(-.5, 1.4) if not TALL else rnd.uniform(2.2, 3.9), rnd.uniform(-1, 1), .4 + i * .42), tint=(210, 250, 255))
    for x, z, k, t in ((-3.0, 4.4, .3, .1), (-2.0, 4.9, .24, .2), (-3.3, 5.3, .22, 0)) if TALL else ((-5.0, 3.6, .3, .1), (-4.0, 4.1, .24, .2), (-5.4, 4.4, .22, 0)):
        fish((x, 3, z), k, t, ((255, 120, 60), (255, 190, 60)))


def lava_lamps():
    world((90, 40, 120), .4)
    camera((0, -16, 3.8), (0, 0, 3.7 if TALL else 3.35), 28 if TALL else 41)
    light("AREA", (-6, -7, 9), (0, 0, 3), 500, (255, 120, 220), 3)
    light("AREA", (7, -5, 8), (0, 0, 3), 500, (110, 170, 255), 3)
    box("Shelf", (40, 5, 3), mat((90, 44, 130), rough=.25), bevel=.08, loc=(0, 0, -1.5))
    chrome, rnd = mat((206, 212, 232), 0, .22, .4), random.Random(12)
    looks = [((255, 70, 150), (90, 20, 110), (255, 170, 220)), ((255, 140, 30), (150, 30, 40), (255, 226, 120)), ((60, 240, 130), (10, 80, 120), (200, 255, 190)), ((80, 200, 255), (30, 30, 140), (210, 246, 255))]
    for x, y, k, look in (((-1.95, .4, .86, 0), (0, -.4, 1.05, 1), (1.95, .4, .86, 2)) if TALL else ((-4.4, 0, .86, 3), (-1.5, 0, .92, 0), (1.5, 0, .92, 1), (4.4, 0, .86, 2))):
        wax, liquid, shine = looks[look]
        lamp = empty("Lava lamp", (x, y, 0))
        lamp.scale = [k] * 3
        lathe("Foot", [(0, 0), (.95, 0), (.98, .12), (.55, 1.0), (.72, 1.5), (.72, 1.6), (0, 1.6)], chrome, n=32, parent=lamp)
        glass = [(.7, 1.6), (.88, 2.3), (.86, 3.0), (.68, 4.1), (.46, 5.1)]
        wide = lambda z: next(a + (b - a) * (z - p) / (q - p) for (a, p), (b, q) in zip(glass, glass[1:]) if p <= z <= q)
        lathe("Liquid", glass, mat(liquid, 1), n=32, parent=lamp)
        lathe("Cap", [(.48, 5.1), (.5, 5.15), (.3, 5.9), (0, 5.95)], chrome, n=32, parent=lamp)
        front = lambda z: (0, -wide(z) - .02, z)              # the wax, just in front of the glass so it reads from here
        for bx, z, r, sq in ((0, 1.85, .62, .5), (-.2, 2.55, .42, 1.15), (.26, 3.25, .3, 1.2), (-.12, 3.85, .36, 1.25), (.1, 4.65, .2, 1.1)):
            bx += rnd.uniform(-.06, .06)
            z += rnd.uniform(-.12, .12)
            ball("Wax", r, mat(wax, 1), 3, parent=lamp, loc=(bx, -wide(max(1.65, min(5, z))) * .95, z), scale=(1, .2, sq))
            ball("Wax light", r * .45, mat(shine, 1), 2, parent=lamp, loc=(bx - r * .3, -wide(max(1.65, min(5, z))) * .95 - r * .22, z + r * sq * .35), scale=(1, .1, sq))
        rod("Shine", (-wide(2.2) * .78, -.62, 2.2), (-wide(4.4) * .78, -.44, 4.4), .035, mat((255, 240, 255), 1), parent=lamp)
        d = bpy.data.lights.new("Glow", "POINT")
        d.energy, d.color, d.shadow_soft_size = 70, lin(wax)[:3], .6
        add("Glow", d, (0, -1.6, 1.4), parent=lamp)


# ---------------------------------------------------------------- modern and arty animations
def ramp_mat(name, stops, source):
    """Glows in the colors of a ramp. source: "height", or "sheen" for the way a surface faces."""
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    t = m.node_tree
    t.nodes.clear()
    new, link = t.nodes.new, t.links.new
    out, glow, ramp = new("ShaderNodeOutputMaterial"), new("ShaderNodeEmission"), new("ShaderNodeValToRGB")
    e = ramp.color_ramp.elements
    while len(e) < len(stops):
        e.new(.5)
    for one, (at, color) in zip(e, stops):
        one.position, one.color = at, lin(color)
    split = new("ShaderNodeSeparateXYZ")
    if source == "height":
        link(new("ShaderNodeNewGeometry").outputs["Position"], split.inputs[0])
        link(split.outputs["Z"], ramp.inputs[0])
    else:                                                     # bands that run over it, as on a soap film
        turn = new("ShaderNodeVectorTransform")
        turn.vector_type, turn.convert_from, turn.convert_to = "NORMAL", "WORLD", "CAMERA"
        link(new("ShaderNodeNewGeometry").outputs["Normal"], turn.inputs[0])
        link(turn.outputs[0], split.inputs[0])
        sums = [new("ShaderNodeMath") for _ in range(3)]
        for n, k in zip(sums, (.42, .28, .5)):
            n.operation = "MULTIPLY_ADD"
            n.inputs[1].default_value = k
        link(split.outputs["Y"], sums[0].inputs[0])
        sums[0].inputs[2].default_value = .5
        link(split.outputs["X"], sums[1].inputs[0])
        link(sums[0].outputs[0], sums[1].inputs[2])
        link(sums[1].outputs[0], ramp.inputs[0])
        t.nodes.remove(sums[2])
    link(ramp.outputs[0], glow.inputs["Color"])
    link(glow.outputs[0], out.inputs["Surface"])
    return m


def silk():
    """Folds of bright cloth, waving. Two shapes a quarter wave apart make a wave that travels and loops."""
    world((150, 150, 190), .5)
    light("SUN", (-6, -8, 12), (0, 0, 0), 3.2, (255, 244, 232))
    light("SUN", (10, -4, -3), (0, 0, 0), 1.2, (130, 150, 255))
    light("SUN", (2, -14, -9), (0, 0, 0), 2.4, (255, 226, 200))
    colors = [(28, 38, 190), (62, 70, 250), (136, 70, 246), (226, 60, 200), (255, 84, 120), (255, 146, 70), (255, 206, 96)]
    fan = empty("Fan", rot=(0, -.62 if TALL else -.42, 0))
    nx, ny, long = 60, 8, 26
    for i, color in enumerate(colors):
        verts, waves = [], ([], [])
        for q in range(nx + 1):
            x = (q / nx - .5) * long
            for p in range(ny + 1):
                v = p / ny
                z = (3 - i) * 1.35 + (v - .5) * 2.5
                verts.append((x, i * .55 + .5 * math.sin(v * math.pi), z))
                a, big = x * .42 + i * .55 + v * .5, 1.0 + .12 * i
                for shape, w in zip(waves, (math.sin(a), -math.cos(a))):
                    shape.append((x, i * .55 + .5 * math.sin(v * math.pi) + 1.1 * w * (v - .1), z + big * w))
        faces = [(q * (ny + 1) + p, (q + 1) * (ny + 1) + p, (q + 1) * (ny + 1) + p + 1, q * (ny + 1) + p + 1) for q in range(nx) for p in range(ny)]
        o = poly("Silk", verts, faces, mat(color, 0, .34), parent=fan)
        for f in o.data.polygons:
            f.use_smooth = True
        o.shape_key_add(name="Still")
        for shape in waves:
            k = o.shape_key_add(name="Wave")
            k.slider_min = -1
            for v, at in zip(k.data, shape):
                v.co = at
        for f in range(FRAMES):
            a = 2 * math.pi * f / FRAMES
            for k, value in zip(o.data.shape_keys.key_blocks[1:], (math.cos(a), math.sin(a))):
                k.value = value
                k.keyframe_insert("value", frame=f)
    camera((0, -40, 0), (0, 0, 0), 14 if TALL else 18)


def liquid():
    """Drops of oily chrome that run together."""
    world((0, 0, 0), 0)
    m = ramp_mat(f"Oil {NAME}", [(0, (24, 10, 70)), (.18, (60, 40, 200)), (.34, (30, 170, 240)), (.46, (190, 255, 236)), (.58, (255, 255, 255)),
                                 (.68, (255, 176, 214)), (.8, (240, 84, 190)), (.92, (110, 60, 220)), (1, (40, 20, 110))], "sheen")
    mb = bpy.data.metaballs.new(f"Liquid {NAME}")
    mb.resolution = mb.render_resolution = .11
    mb.threshold = .5
    mb.materials.append(m)
    add(f"Liquid {NAME}", mb)
    rnd = random.Random(5)
    drops = [(0, 0, 0, 2.6)] + [(rnd.uniform(0, 6.28), rnd.uniform(.7, 1.5), rnd.uniform(0, 6.28), rnd.uniform(1.0, 1.7)) for _ in range(8)]
    for i, (a, speed, tilt, size) in enumerate(drops):
        e = mb.elements.new()
        e.radius = size
        for f in range(FRAMES):
            out = 0 if i == 0 else (3.5 * (1 - smooth(f / 40)) + 1.0 + .7 * math.sin(f * .11 + i * 2)) * (1 - .55 * smooth((f - 42) / 12))
            t = a + speed * f * .085
            p = Vector((math.cos(t) * out, math.sin(t) * out * .7, math.sin(t + tilt) * out * (1.15 if TALL else .8)))
            if i == 0:
                p = Vector((.35 * math.sin(f * .13), 0, .3 * math.cos(f * .1)))
            e.co = p
            e.keyframe_insert("co", frame=f)
    camera((0, -30, 0), (0, 0, -.7), 15 if TALL else 21)


def ripple():
    """A field of columns with waves running out from the middle."""
    world((0, 0, 0), 0)
    top = ramp_mat(f"Tops {NAME}", [(0, (12, 20, 76)), (.3, (26, 70, 190)), (.52, (30, 180, 220)), (.72, (110, 250, 200)), (.92, (250, 255, 220))], "height")
    side = [mat((8, 12, 46), 1), mat((16, 30, 92), 1)]
    n, gap = 9, 1.0
    for ix in range(-n, n + 1):
        for iy in range(-n, n + 1):
            if abs(ix) + abs(iy) > n * 1.35:
                continue
            o = box("Column", (.84, .84, 7), [side[0], side[1], top], loc=(ix * gap, iy * gap, -3))
            for p in o.data.polygons:
                p.material_index = 2 if p.normal.z > .5 else 1 if p.normal.x > .5 or p.normal.x < -.5 else 0
            r = math.hypot(ix, iy)
            for f in range(FRAMES):
                a = r * .85 - 2 * math.pi * f / 16
                key(o, f, location=(ix * gap, iy * gap, -3.5 + .5 + .48 * math.sin(a) * math.exp(-r * .07)))
    camera((22, -22, 21), (0, 0, -.6 if TALL else -.3), 17 if TALL else 23)


def letters():
    """The name in thick letters, dropped on the floor in two rows."""
    world((214, 206, 255), .75)
    light("SUN", (-7, -12, 14), (0, 0, 0), 2.8, (255, 246, 230))
    light("AREA", (9, -9, 5), (0, 0, 2), 500, (255, 120, 190), 6)
    font = bpy.data.fonts.load("C:/Windows/Fonts/ariblk.ttf", check_existing=True)
    colors = [(255, 92, 72), (255, 190, 40), (60, 206, 170), (70, 124, 255), (180, 90, 250), (255, 110, 180)]
    box("Floor", (300, 90, 1), mat((44, 30, 104), rough=.8), loc=(0, 0, -.5))
    rows = (NAME[:3], NAME[3:])
    for row, text in enumerate(rows):
        spots = ((-2.85, -.05, 3.05) if NAME[0] == "A" else (-2.55, .05, 2.6)) if row else (-1.95, 1.15, 3.35)
        for i, ch in enumerate(text):
            c = bpy.data.curves.new("Letter", "FONT")
            c.body, c.font, c.size, c.extrude, c.bevel_depth, c.bevel_resolution = ch, font, 4.0, .7, .07, 1
            c.align_x = "CENTER"
            c.materials.append(mat(colors[row * 3 + i], 0, .35))
            z0 = .02 if row else 3.0
            spot = empty("Spot", (spots[i], 0, z0))
            o = add("Letter", c, (0, 0, 0), (math.pi / 2, 0, 0), spot)
            start = -4 + (0 if row else 18) + i * 6
            for f in range(FRAMES):
                t, sq, dz = f - start, 1, 0
                if t < 0:
                    dz, turn = 40, 2.4               # waits out of sight
                elif t < 7:
                    dz, turn = 11 * (1 - (t / 7) ** 2), 2.4 * (1 - t / 7)
                else:
                    u = t - 7
                    turn = 0
                    sq = 1 - .32 * math.exp(-u * .3) * math.cos(u * 1.0)
                hop = f - 45 - (i + row * 1.5) * 1.5          # a wave through them once they stand
                if 0 <= hop < 8:
                    dz += .55 * math.sin(math.pi * hop / 8)
                key(spot, f, location=(spots[i], 0, z0 + dz), rotation_euler=(0, 0, turn), scale=(2 - sq, 1, sq))
    cam = camera((0, -30, 7), (0, 0, 2.9), 15.4 if TALL else 18.6)
    for f in range(FRAMES):
        a = -.34 + .5 * smooth(f / 62) + .001 * f
        cam.location = (30 * math.sin(a), -30 * math.cos(a), 6.4)
        aim(cam, (.15, 0, 2.9 if TALL else 2.95))
        key(cam, f, location=cam.location, rotation_euler=cam.rotation_euler)


def disc_shape(name, r, m, squash=1, arc=(0, 360), thick=.1, n=40, **where):
    """A flat plate in the XZ plane, facing the camera: a disc, or a slice of one."""
    a0, a1 = math.radians(arc[0]), math.radians(arc[1])
    whole = arc[1] - arc[0] >= 360
    rim = [(r * math.cos(a0 + (a1 - a0) * i / n), r * squash * math.sin(a0 + (a1 - a0) * i / n)) for i in range(n if whole else n + 1)]
    return plate(name, rim if whole else rim + [(0, 0)], m, thick, **where)


def plate(name, rim, m, thick=.1, **where):
    k = len(rim)
    verts = [(x, y, z) for y in (-thick / 2, thick / 2) for x, z in rim]
    faces = [tuple(range(k)), tuple(range(2 * k - 1, k - 1, -1))] + [(i, (i + 1) % k, (i + 1) % k + k, i + k) for i in range(k)]
    return poly(name, verts, faces, m, **where)


def mobile():
    """A hanging mobile after the sculptors of the fifties, turning in a gallery."""
    world((255, 250, 240), .9)
    light("SUN", (-6, -10, 9), (0, 0, 0), 1.6)
    ink, red, yellow, blue = mat((26, 26, 30), 0, .6), mat((224, 40, 32), 0, .5), mat((250, 190, 20), 0, .5), mat((30, 84, 190), 0, .5)
    leaf = lambda s: [(s * x, s * z) for x, z in ((-1.1, .1), (-.7, .62), (0, .7), (.75, .46), (1.25, -.12), (.6, -.5), (-.2, -.58), (-.85, -.4))]
    tall = 1.0 if TALL else .8
    wide = .86 if TALL else 1.22
    top = empty("Hook", (0, 0, 5.6 * tall))
    rod("Thread", (0, 0, 0), (0, 0, 4), .05, ink, parent=top)
    parent, at, shapes = top, Vector((0, 0, 0)), [("leaf", red, 1.25), ("disc", ink, .95), ("leaf", yellow, 1.0), ("disc", red, .74), ("leaf", blue, .85), ("disc", yellow, .62)]
    arms = [(3.0, 1.7), (2.6, 1.6), (2.2, 1.5), (1.8, 1.3), (1.4, 1.1)]
    for i, (far, near) in enumerate(arms):
        far, near = far * wide, near * wide
        side = 1 if i % 2 else -1
        arm = empty("Arm", at, parent=parent)
        bow = [Vector((side * (near - (near + far) * q / 8), 0, -.55 * ((q / 8 - .4) * 1.7) ** 2)) for q in range(9)]
        for a, b in zip(bow, bow[1:]):
            rod("Wire", a, b, .07, ink, 6, arm)
        kind, m, size = shapes[i]
        end = bow[-1]
        if kind == "leaf":
            plate("Leaf", leaf(size), m, parent=arm, loc=end + Vector((-side * size * .5, 0, -size * .45)), rot=(.15, .3 * side, .2))
        else:
            disc_shape("Disc", size, m, parent=arm, loc=end + Vector((-side * size * .3, 0, -size * .8)), rot=(.1, 0, -.25))
        speed, start = (1, -1, 2, -1, 1)[i], (.35, -.5, .5, .3, -.4)[i]
        for f in range(FRAMES):
            sway = start + speed * .62 * math.sin(2 * math.pi * f / FRAMES + i * .9) + (2 * math.pi * f / FRAMES if i in (2, 4) else 0)
            key(arm, f, rotation_euler=(0, .05 * math.sin(2 * math.pi * f / FRAMES + i), sway))
        hang = Vector((bow[0].x, 0, bow[0].z - 1.55 * tall))
        rod("Thread", bow[0], hang, .045, ink, parent=arm)
        parent, at = arm, hang
    kind, m, size = shapes[-1]
    disc_shape("Disc", size, m, parent=parent, loc=at + Vector((0, 0, -size * .8)), rot=(0, 0, .3))
    camera((0, -40, 0), (0, 0, 0), 15.5 if TALL else 20)


def tiles():
    """A wall of blocks, each with a shape on every side, turning over from one pattern to the next."""
    world((255, 255, 255), .72)
    light("SUN", (-6, -14, 9), (0, 0, 0), 1.5)
    cream, ink, red, yellow, blue, teal = [mat(c, 0, .8) for c in ((244, 232, 208), (28, 28, 36), (226, 62, 40), (246, 182, 34), (28, 78, 160), (70, 160, 150))]
    paper = [cream, red, yellow, blue, ink, teal]
    nx, nz = (4, 5) if TALL else (5, 4)
    rnd, s = random.Random(11 if TALL else 4), 2.0
    for ix in range(nx):
        for iz in range(nz):
            block = empty("Turn", ((ix - (nx - 1) / 2) * s, 0, (iz - (nz - 1) / 2) * s))
            across = rnd.random() < .5
            core = box("Block", (s * .985, s * .985, s * .985), ink, parent=block)
            last = None
            for side in range(4):
                face = empty("Side", parent=block, rot=(-side * math.pi / 2, 0, 0) if across else (0, 0, -side * math.pi / 2))
                ground = rnd.choice([c for c in paper if c is not last])
                last = ground
                fore = rnd.choice([c for c in paper if c is not ground and {c.name, ground.name} != {ink.name, blue.name}])
                more = rnd.choice([c for c in paper if c not in (ground, fore)])
                h, y = s / 2, -s / 2
                plate("Paper", [(-h, -h), (h, -h), (h, h), (-h, h)], ground, .02, parent=face, loc=(0, y - .01, 0))
                turn = (0, rnd.randrange(4) * math.pi / 2, 0)
                spot = empty("Shape", (0, y - .04, 0), turn, face)
                kind = rnd.choice(("quarter", "quarter", "half", "disc", "triangle", "arches", "bars", "leaf"))
                if kind == "quarter":
                    disc_shape("Quarter", s, fore, arc=(0, 90), thick=.02, parent=spot, loc=(-h, 0, -h))
                    disc_shape("Quarter", s * .45, more, arc=(0, 90), thick=.02, parent=spot, loc=(-h, -.03, -h))
                elif kind == "half":
                    disc_shape("Half", h, fore, arc=(0, 180), thick=.02, parent=spot, loc=(0, 0, 0))
                    disc_shape("Half", h, more, arc=(0, 180), thick=.02, parent=spot, loc=(0, 0, -h))
                elif kind == "disc":
                    disc_shape("Disc", h * .8, fore, thick=.02, parent=spot)
                    disc_shape("Disc", h * .36, more, thick=.02, parent=spot, loc=(0, -.03, 0))
                elif kind == "triangle":
                    plate("Triangle", [(-h, -h), (h, -h), (-h, h)], fore, .02, parent=spot)
                elif kind == "arches":
                    for r, c in ((s, fore), (s * .74, ground), (s * .5, more), (s * .25, ground)):
                        disc_shape("Arch", r, c, arc=(0, 90), thick=.02, parent=spot, loc=(-h, -.02 * (2.2 - r), -h))
                elif kind == "bars":
                    for q in range(2):
                        plate("Bar", [(-h, -h + s * (.25 + q * .5)), (h, -h + s * (.25 + q * .5)), (h, -h + s * (.5 + q * .5)), (-h, -h + s * (.5 + q * .5))], fore, .02, parent=spot)
                else:
                    for q in (0, math.pi):
                        rim = [(s * math.cos(a) - h, s * math.sin(a) - h) for a in [math.pi / 2 * v / 14 for v in range(15)]]
                        plate("Leaf", [(x * math.cos(q) - z * math.sin(q), x * math.sin(q) + z * math.cos(q)) for x, z in rim], fore, .02, parent=spot)
            for f in range(FRAMES):
                a = 0
                for start in (4, 24, 43):
                    a += smooth((f - start - (ix + (nz - 1 - iz)) * 1.4) / 7)
                a *= math.pi / 2
                key(block, f, rotation_euler=(a, 0, 0) if across else (0, 0, a))
    cam = camera((0, -40, 0), (0, 0, 0), 2 * math.degrees(math.atan((nx * s / 2 - .22) / 39)))
    for f in range(FRAMES):                                   # drifts closer, so it never stands still
        key(cam, f, location=(.35 * math.sin(f * .1), -40 + .02 * f, .25 * math.cos(f * .1)))


def crane():
    """A folded paper bird over folded paper hills."""
    world((255, 244, 236), .8)
    light("SUN", (-8, -10, 14), (0, 0, 0), 2.2, (255, 244, 224))
    hills = [((250, 176, 150), 14, 1.4, 3.4), ((232, 120, 122), 9, .4, 3.0), ((158, 76, 120), 5, -1.2, 2.6), ((74, 46, 98), 1, -3.0, 2.2)]
    low = 0 if TALL else .1
    for i, (color, y, z, big) in enumerate(hills):
        rnd, m = random.Random(30 + i), mat(color, 0, .9)
        dark = mat(tuple(int(v * .84) for v in color), 0, .9)
        span, n = 32, 8
        ups = [(k * span / n + rnd.uniform(-.9, .9), z + rnd.uniform(.45, 1) * big) for k in range(n)]
        lows = [((k + .5) * span / n, z - rnd.uniform(0, .5)) for k in range(n)]
        strip = empty("Hills")
        for turn in range(-1, 3):
            for k in range(n):
                x, top = ups[k][0] + turn * span, ups[k][1]
                l, r = lows[k - 1], lows[k]
                lx, rx = l[0] + (turn - (1 if k == 0 else 0)) * span, r[0] + turn * span
                fold = x + rnd.uniform(-.5, .5)
                poly("Lit fold", [(lx, y, l[1]), (x, y - .5, top), (fold, y - .9, -14), (lx, y, -14)], [(0, 1, 2, 3)], m, parent=strip)
                poly("Dark fold", [(x, y - .5, top), (rx, y, r[1]), (rx, y, -14), (fold, y - .9, -14)], [(0, 1, 2, 3)], dark, parent=strip)
        go = (.5, 1, 1.5, 2)[i] * span / 2
        for f in range(FRAMES):
            key(strip, f, location=(-go * f / FRAMES, 0, low))
    white, shade, beak = mat((255, 252, 246), 0, .9), mat((222, 214, 226), 0, .9), mat((74, 46, 98), 0, .9)
    bird = empty("Crane")
    poly("Body", [(-1.1, 0, .1), (.0, -.42, .15), (1.1, 0, .2), (0, .42, .15), (0, 0, -.75), (0, 0, .55)],
         [(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4), (0, 5, 1), (1, 5, 2), (2, 5, 3), (3, 5, 0)], [white], parent=bird)
    poly("Neck", [(.8, -.14, .0), (.8, .14, .0), (.45, 0, .5), (2.3, 0, 1.75)], [(0, 2, 3), (1, 3, 2), (0, 3, 1)], shade, parent=bird)
    poly("Head", [(2.3, -.03, 1.8), (2.02, 0, 1.5), (3.0, 0, 1.36), (2.3, .1, 1.7)], [(0, 1, 2), (0, 2, 3)], beak, parent=bird)
    poly("Tail", [(-.8, -.14, .0), (-.8, .14, .0), (-.45, 0, .45), (-2.7, 0, 1.5)], [(0, 3, 2), (1, 2, 3), (0, 1, 3)], shade, parent=bird)
    wings = []
    for s in (-1, 1):
        root = empty("Wing", (0, 0, .4), parent=bird)
        poly("Inner wing", [(-.95, 0, 0), (.95, 0, 0), (.45, s * 1.7, .12), (-.75, s * 1.7, 0)], [(0, 1, 2, 3)], white if s < 0 else shade, parent=root)
        tip = empty("Tip", (0, s * 1.7, .04), parent=root)
        poly("Outer wing", [(-.75, 0, 0), (.45, 0, .08), (-.75, s * 2.0, 0)], [(0, 1, 2)], shade if s < 0 else white, parent=tip)
        wings.append((s, root, tip))
    for f in range(FRAMES):
        a = 2 * math.pi * f / 16
        for s, root, tip in wings:
            key(root, f, rotation_euler=(s * (.32 + .62 * math.sin(a)), 0, 0))
            key(tip, f, rotation_euler=(s * (.1 + .55 * math.sin(a - .9)), 0, 0))
        b = 2 * math.pi * f / FRAMES
        key(bird, f, location=(.5 * math.sin(b), -8, (2.2 if TALL else 1.5) - .28 * math.sin(a) + .4 * math.sin(b * 2)), rotation_euler=(.38, -.08 + .07 * math.cos(b * 2), -.42))
    camera((0, -44, 3.2), (0, 0, 1.1), 12.5 if TALL else 17)


def one_line():
    """A face drawn without lifting the pen, over cut-out shapes."""
    world((255, 255, 255), 1)
    k = 1.0 if TALL else .84
    shapes = [((240, 132, 92), 2.15, (-1.0, 3, 1.5), 1.05, 2), ((74, 150, 146), 1.7, (1.35, 3.2, -1.9), .8, 10), ((246, 196, 84), 1.05, (1.75, 2.8, 2.4), 1, 18)]
    if not TALL:
        shapes = [((240, 132, 92), 2.1, (-1.7, 3, .9), 1.05, 2), ((74, 150, 146), 1.7, (2.3, 3.2, -1.5), .8, 10), ((246, 196, 84), 1.05, (2.9, 2.8, 1.9), 1, 18)]
    for i, (color, r, at, squash, start) in enumerate(shapes):
        rim = []
        for q in range(48):
            a = 2 * math.pi * q / 48
            w = r * (1 + (.09 * math.sin(2 * a + i) + .06 * math.sin(3 * a + 2 * i) if i < 2 else 0))
            rim.append((w * math.cos(a), w * squash * math.sin(a)))
        o = plate("Cut-out", rim, mat(color, 1), .05, loc=at)
        for f in range(FRAMES):
            t = smooth((f - start) / 9)
            key(o, f, scale=[max(.001, t * (1 + .12 * math.sin(math.pi * t)))] * 3, rotation_euler=(0, .5 * (1 - t) + .16 * math.sin(2 * math.pi * f / FRAMES + i), 0))
    # hair, forehead, nose, lips, chin, neck, shoulder, then back up through ear and brow to the closed eye
    pts = [(1.9, -4.9), (1.5, -3.6), (1.35, -2.5), (1.9, -1.2), (2.2, .4), (1.9, 2.0), (.9, 3.1), (-.5, 3.25), (-1.5, 2.5), (-1.72, 1.6), (-1.62, .95),
           (-1.95, .3), (-2.38, -.42), (-2.2, -.68), (-1.78, -.72), (-1.8, -.98), (-2.12, -1.22), (-1.72, -1.42), (-2.0, -1.66), (-1.66, -1.98), (-1.72, -2.45),
           (-1.3, -2.82), (-.5, -2.7), (.35, -2.0), (.85, -1.0), (1.05, -.1), (1.3, .35), (1.2, .85), (.8, .8), (.62, .3), (.8, -.15), (.45, .2), (.1, 1.1),
           (-.5, 1.62), (-1.2, 1.36), (-.6, 1.36), (-.1, .78), (-.55, .46), (-1.1, .62), (-.6, .72), (-.12, .74)]
    c = bpy.data.curves.new("Line", "CURVE")
    c.dimensions, c.bevel_depth, c.bevel_resolution, c.resolution_u, c.use_fill_caps = "3D", .085 if TALL else .1, 2, 10, True
    s = c.splines.new("BEZIER")
    s.bezier_points.add(len(pts) - 1)
    for i, (p, (x, z)) in enumerate(zip(s.bezier_points, pts)):
        here, a, b = Vector((x * k, 0, z * k)), pts[max(0, i - 1)], pts[min(len(pts) - 1, i + 1)]
        way = Vector(((b[0] - a[0]) * k, 0, (b[1] - a[1]) * k)).normalized()
        p.handle_left_type = p.handle_right_type = "FREE"
        before, after = [math.dist(pts[i], q) * k / 3 for q in (a, b)]
        p.co, p.handle_left, p.handle_right = here, here - way * before, here + way * after
    c.materials.append(mat((30, 28, 40), 1))
    add("Line", c, (.1 if TALL else -.3, 0, .15))
    c.bevel_factor_mapping_end = "SPLINE"
    for f in range(FRAMES):
        c.bevel_factor_end = min(1, .03 + .97 * (f / 50) ** 1.25)
        c.keyframe_insert("bevel_factor_end", frame=f)
    ear = ball("Earring", .2, mat((226, 52, 48), 1), 2)
    for f in range(FRAMES):                                   # it swings from the ear at the end
        a = .5 * math.cos((f - 50) * .45) * math.exp(-max(0, f - 50) * .06)
        at = Vector((.8 * k + (.1 if TALL else -.3), -.3, -.15 * k + .15))
        key(ear, f, location=at + Vector((.55 * math.sin(a), 0, -.55 * math.cos(a))), scale=[smooth((f - 46) / 5) or .001] * 3)
    camera((0, -40, 0), (0, 0, -.45 if TALL else -.2), 9.6 if TALL else 14)


# ---------------------------------------------------------------- shader pieces
class Nodes:
    """Short names for wiring up a shader."""

    def __init__(self, name):
        self.m = bpy.data.materials.new(f"{name} {NAME}")
        self.m.use_nodes = True
        self.t = self.m.node_tree
        self.t.nodes.clear()

    def node(self, kind, *inputs, **settings):
        n = self.t.nodes.new("ShaderNode" + kind)
        for k, v in settings.items():
            setattr(n, k, v)
        for i, v in enumerate(inputs):
            if v is None:
                continue
            if isinstance(v, bpy.types.NodeSocket):
                self.t.links.new(v, n.inputs[i])
            else:
                n.inputs[i].default_value = v
        return n

    def math(self, op, *inputs):
        return self.node("Math", *inputs, operation=op).outputs[0]

    def clock(self, values):
        """A number that changes with the frames."""
        n = self.t.nodes.new("ShaderNodeValue")
        for f, v in enumerate(values):
            n.outputs[0].default_value = v
            n.outputs[0].keyframe_insert("default_value", frame=f)
        return n.outputs[0]

    def ramp(self, value, stops, steps=False):
        n = self.node("ValToRGB", value)
        n.color_ramp.interpolation = "CONSTANT" if steps else "LINEAR"
        e = n.color_ramp.elements
        while len(e) < len(stops):
            e.new(.5)
        for one, (at, color) in zip(e, stops):
            one.position, one.color = at, lin(color)
        return n.outputs[0]

    def finish(self, color, strength=1.0, cover=None):
        out = self.node("OutputMaterial")
        shine = self.node("Emission", color, strength).outputs[0]
        if cover is not None:
            shine = self.node("MixShader", cover, self.node("BsdfTransparent").outputs[0], shine).outputs[0]
        self.t.links.new(shine, out.inputs[0])
        return self.m


def screen_plane(m):
    """A plate that fills the picture, 8 units wide, for shaders that paint everything."""
    h = 8 * (1.25 if TALL else .8)
    poly("Canvas", [(-4.2, 0, -h / 2 - .2), (4.2, 0, -h / 2 - .2), (4.2, 0, h / 2 + .2), (-4.2, 0, h / 2 + .2)], [(0, 1, 2, 3)], m)
    camera((0, -40, 0), (0, 0, 0), 2 * math.degrees(math.atan(4 / 40)))


def hologram():
    """The radio as a hologram: scan lines, bright edges, and a front of noise that builds it up."""
    world((0, 0, 0), 0)
    n = Nodes("Hologram")
    place = n.node("NewGeometry")
    x, y, z = n.node("SeparateXYZ", place.outputs["Position"]).outputs[:3]
    build = n.clock([-1 + 10.6 * smooth((f - 3) / 34) for f in range(FRAMES)])
    run = n.clock([f * .11 for f in range(FRAMES)])
    rough = n.node("TexNoise", place.outputs["Position"], None, 2.2, 2.0).outputs[0]
    front = n.math("SUBTRACT", n.math("ADD", build, n.math("MULTIPLY", rough, 1.6)), n.math("ADD", z, .8))
    there = n.math("GREATER_THAN", front, 0)
    hot = n.math("LESS_THAN", front, .34)                     # the glowing front
    lines = n.math("GREATER_THAN", n.math("FRACT", n.math("ADD", n.math("MULTIPLY", z, 2.6), run)), .42)
    edge = n.node("LayerWeight", .42).outputs["Facing"]
    sweep = n.math("LESS_THAN", n.math("ABSOLUTE", n.math("SUBTRACT", n.math("FRACT", n.math("SUBTRACT", n.math("MULTIPLY", z, .11), n.math("MULTIPLY", run, .42))), .5)), .05)
    level = n.math("ADD", n.math("ADD", n.math("MULTIPLY", edge, .75), n.math("MULTIPLY", lines, .2)), n.math("MULTIPLY", sweep, .4))
    level = n.math("ADD", level, n.node("SeparateColor", n.node("ObjectInfo").outputs["Color"]).outputs[0])
    level = n.math("MAXIMUM", level, n.math("MULTIPLY", hot, 1.0))
    color = n.ramp(level, [(0, (4, 24, 70)), (.22, (10, 74, 160)), (.45, (20, 170, 230)), (.7, (120, 246, 255)), (.95, (255, 255, 255))])
    m = n.finish(color, 1.0, there)
    m.surface_render_method = "DITHERED"
    radio = empty("Radio", (0, 0, .5))
    before = set(S.collection.all_objects)
    handheld(radio)
    for o in set(S.collection.all_objects) - before:
        if o.type == "MESH":
            o.color = (.62 if o.name.startswith("Screen") else .3 if o.name.startswith(("Key", "Knob")) else 0, 0, 0, 1)
            for slot in o.material_slots:
                slot.link = "OBJECT"
                slot.material = m
    mast = next(o for o in set(S.collection.all_objects) - before if o.name.startswith("Antenna"))
    mast.scale.z, mast.location.z = .5, 5.4                   # a short one, so the radio can be big
    for f in range(FRAMES):
        key(radio, f, location=(0, 0, .5 + .12 * math.sin(f * .2)), rotation_euler=(0, 0, -2.6 + 2.85 * smooth(f / 56) + .0025 * f))
    base = empty("Projector")
    lathe("Base", [(0, -.5), (2.5, -.5), (2.5, -.2), (2.1, 0), (0, 0)], mat((20, 30, 62), 1), n=40, parent=base)
    lathe("Lamp", [(2.1, .02), (1.75, .06)], mat((120, 246, 255), 1), n=40, parent=base)
    lathe("Rim", [(2.52, -.42), (2.52, -.3)], mat((20, 170, 230), 1), n=40, parent=base)
    camera((0, -30, 6), (0, 0, 3.3), 12.6 if TALL else 17.6)


def warped(n, scale, detail=2.0):
    """Noise whose own place is pushed about by noise, twice: the look of ink in water."""
    at = n.node("NewGeometry").outputs["Position"]
    go = n.clock([.028 * f for f in range(FRAMES)])
    push = at
    for strength in (1.5, 2.4):
        v = n.node("TexNoise", push, go, scale * .6, 1.0, noise_dimensions="4D").outputs["Color"]
        v = n.node("VectorMath", v, (.5, .5, .5), operation="SUBTRACT").outputs[0]
        v = n.node("VectorMath", v, None, None, operation="SCALE")
        v.inputs["Scale"].default_value = strength / scale
        push = n.node("VectorMath", at, v.outputs[0], operation="ADD").outputs[0]
    return n.node("TexNoise", push, go, scale, detail, noise_dimensions="4D").outputs[0]


def ink():
    """Ink spreading in water, in bands like marbled paper."""
    world((0, 0, 0), 0)
    n = Nodes("Ink")
    v = warped(n, .55)
    wide = n.math("ADD", n.math("MULTIPLY", n.math("SUBTRACT", v, .5), 2.1), .5)
    screen_plane(n.finish(n.ramp(wide, [(0, (10, 14, 44)), (.2, (18, 60, 120)), (.32, (20, 140, 160)), (.42, (150, 222, 200)), (.47, (250, 240, 214)),
                                        (.51, (226, 170, 60)), (.55, (250, 240, 214)), (.62, (246, 130, 120)), (.75, (190, 40, 100)), (.9, (70, 16, 80))])))


def kaleidoscope():
    """Stained glass folded eight ways round the middle."""
    world((0, 0, 0), 0)
    n = Nodes("Kaleidoscope")
    x, _, z = n.node("SeparateXYZ", n.node("NewGeometry").outputs["Position"]).outputs[:3]
    r = n.math("SQRT", n.math("ADD", n.math("MULTIPLY", x, x), n.math("MULTIPLY", z, z)))
    turn = n.clock([.012 * f for f in range(FRAMES)])
    a = n.math("PINGPONG", n.math("ADD", n.math("ARCTAN2", z, x), turn), math.pi / 8)
    flow = n.clock([1.3 + 1.5 * smooth(f / 70) + .012 * f for f in range(FRAMES)])
    at = n.node("CombineXYZ", n.math("ADD", n.math("MULTIPLY", r, n.math("COSINE", a)), flow), n.math("MULTIPLY", r, n.math("SINE", a)), n.math("MULTIPLY", flow, .7)).outputs[0]
    cells = n.node("TexVoronoi", at, feature="F1")
    cells.inputs["Scale"].default_value, cells.inputs["Randomness"].default_value = 1.05, .9
    lead = n.node("TexVoronoi", at, feature="DISTANCE_TO_EDGE")
    lead.inputs["Scale"].default_value, lead.inputs["Randomness"].default_value = 1.05, .9
    pick = n.node("SeparateColor", cells.outputs["Color"]).outputs[0]
    glass = n.ramp(pick, [(0, (20, 40, 130)), (.14, (230, 44, 80)), (.28, (255, 180, 40)), (.42, (20, 160, 170)), (.56, (124, 50, 180)), (.7, (255, 240, 210)), (.84, (255, 110, 50))], steps=True)
    light_ = n.math("SUBTRACT", 1.12, n.math("MULTIPLY", cells.outputs["Distance"], .55))
    line = n.math("GREATER_THAN", lead.outputs["Distance"], .045)
    screen_plane(n.finish(glass, n.math("MULTIPLY", light_, line)))


# ---------------------------------------------------------------- plain art, no names
TURN = 2 * math.pi


def view():
    """Looks straight at the XZ plane, 8 wide and as tall as the screen makes it. Returns the height."""
    camera((0, -60, 0), (0, 0, 0), 2 * math.degrees(math.atan(4 / 60)))
    return 10 if TALL else 6.4


def paper_sea():
    """Waves cut from paper, a moon and a paper boat."""
    world((255, 255, 255), .7)
    light("SUN", (-5, -9, 9), (0, 0, 0), 1.9, (255, 246, 230))
    h = view()
    disc_shape("Moon", 1.75 if TALL else 1.35, mat((255, 238, 196), 0, .9), loc=(.9 if TALL else 1.5, 6, h * .2))
    colors = [(150, 214, 208), (92, 180, 188), (52, 138, 166), (34, 96, 140), (26, 62, 108), (18, 36, 74)]
    foam = mat((250, 246, 232), 0, .9)
    for i, color in enumerate(colors):
        long, tall = 2.5 + .3 * i, .62 + .09 * i
        z = h * (.10 - .105 * i)
        crest = lambda x: tall * (1 - abs(math.sin(math.pi * x / long))) ** 1.25
        xs = [-14 + 28 * q / 336 for q in range(337)]
        wave = empty("Wave")
        for m, up, y in ((foam, .15, 4.12 - i), (mat(color, 0, .9), 0, 4 - i)):
            plate("Paper", [(x, z + up + crest(x)) for x in xs] + [(14, -9), (-14, -9)], m, .08, parent=wave, loc=(0, y, 0))
        way = 1 if i % 2 else -1
        for f in range(FRAMES):
            a = TURN * f / FRAMES
            key(wave, f, location=(way * long * f / FRAMES * (1 if i < 3 else 2), 0, .2 * math.sin(2 * a + i * 1.1)))
        if i == 2:
            boat = empty("Boat")
            red, dark = mat((232, 74, 56), 0, .9), mat((184, 44, 44), 0, .9)
            plate("Hull", [(-1.15, .1), (1.15, .1), (.7, -.55), (-.7, -.55)], red, .1, parent=boat)
            plate("Fold", [(0, .1), (1.15, .1), (.7, -.55), (.1, -.55)], dark, .1, parent=boat, loc=(0, -.05, 0))
            plate("Sail", [(-.62, .1), (.05, 1.45), (.05, .1)], foam, .1, parent=boat, loc=(0, .1, 0))
            plate("Sail", [(.05, .1), (.05, 1.45), (.75, .1)], mat((226, 214, 200), 0, .9), .1, parent=boat, loc=(0, .1, 0))
            for f in range(FRAMES):
                a = TURN * f / FRAMES
                key(boat, f, location=(-.9 + .35 * math.sin(a), 1.5, z + .62 + .24 * math.sin(2 * a + 2)), rotation_euler=(0, .17 * math.sin(2 * a + .6), 0))


def starry():
    """Night in thick strokes: whirling stars, wind, a cypress."""
    world((0, 0, 0), 0)
    h, rnd = view(), random.Random(12)
    blues = [(22, 40, 110), (32, 66, 158), (50, 104, 196), (92, 150, 214), (150, 190, 214)]
    rim = lambda long, wide: [(long * math.cos(TURN * q / 10) * (1 if abs(math.cos(TURN * q / 10)) > .5 else .9), wide * math.sin(TURN * q / 10)) for q in range(10)]
    def stroke(color, x, z, y, turn, long, wide, parent):
        plate("Stroke", rim(long, wide), mat(color, 1), .01, parent=parent, loc=(x, y, z), rot=(0, -turn, 0))
    plate("Night", [(-6, -7), (6, -7), (6, 7), (-6, 7)], mat((16, 26, 78), 1), .01, loc=(0, 9, 0))
    for r in range(int(h / .36) + 2):                         # the wind, a row at a time
        row, z0 = empty("Wind"), h / 2 - r * .36
        x = -9
        while x < 9:
            bend = .42 * math.sin(TURN * x / 6 + z0 * .8)
            slope = math.atan(.42 * TURN / 6 * math.cos(TURN * x / 6 + z0 * .8))
            stroke(rnd.choice(blues[:4]), x, z0 + bend, 6 + rnd.random(), slope, rnd.uniform(.32, .5), .12, row)
            x += rnd.uniform(.5, .72)
        way = 1 if r % 3 else -1
        for f in (0, FRAMES):
            key(row, f, location=(way * (f / FRAMES - .5) * 2.6, 0, 0))
        for c in row.animation_data.action.layers[0].strips[0].channelbags[0].fcurves:
            for p in c.keyframe_points:
                p.interpolation = "LINEAR"
    stars = [(-1.7, h * .27, 1.5), (1.9, h * .1, 1.15), (2.2, h * .38, 1.25)] if TALL else [(-1.0, h * .16, 1.55), (2.6, h * .27, 1.2), (1.6, -h * .16, .85)]
    for s, (cx, cz, big) in enumerate(stars):
        moon = s == 1
        warm = [(255, 250, 200), (255, 222, 92), (250, 184, 48), (206, 206, 130), (120, 176, 200), (60, 116, 196)]
        ball("Glow", big * .24, mat((255, 246, 176), 1), 2, loc=(cx, 3, cz))
        rings = max(4, int(big / .2))
        for q in range(rings):
            r = big * (.26 + .74 * q / (rings - 1))
            turn, count = empty("Whirl", (cx, 4 + q * .05, cz)), max(6, int(TURN * r / .42))
            color = warm[min(5, int(q / rings * 6))]
            for c in range(count):
                a = TURN * c / count + rnd.uniform(-.1, .1)
                tint = tuple(max(0, min(255, v + rnd.randint(-16, 16))) for v in color) if rnd.random() < .3 else color
                stroke(tint, r * math.cos(a), r * math.sin(a), rnd.random() * .04, a + math.pi / 2 + .25, .3, .1, turn)
            for f in range(FRAMES):
                key(turn, f, rotation_euler=(0, -(1.6 - .9 * q / rings) * (1 if s != 1 else -1) * TURN * f / FRAMES / 1.6, 0))
    hill = [(-4.5 + 9 * q / 40, -h * .3 + .35 * math.sin(q * .24 + 1) + .15 * math.sin(q * .6)) for q in range(41)]
    plate("Hill", hill + [(5, -8), (-5, -8)], mat((14, 34, 66), 1), .01, loc=(0, 2, 0))
    for i in range(8):                                        # a village with its lights on
        x = -.6 + i * .56
        z = -h * .37 + .12 * math.sin(i * 2.1)
        plate("House", [(-.22, -.4), (.22, -.4), (.22, .1), (0, .34), (-.22, .1)], mat(((30, 50, 96), (40, 66, 112))[i % 2], 1), .01, loc=(x, 1.5, z))
        plate("Window", [(-.08, -.16), (.1, -.16), (.1, .04), (-.08, .04)], mat((255, 212, 84), 1), .01, loc=(x, 1.4, z))
    foot = (-2.9 if TALL else -3.1, 1, -h * .55)
    for k, (wide, tall, color) in enumerate(((.95, .82, (12, 26, 34)), (.62, .7, (24, 54, 46)), (.3, .55, (46, 84, 54)))):
        side = [(wide * math.sin(math.pi * q / 16) ** .8 * (1 - .55 * q / 16) * (1 + .12 * math.sin(q * 2.4)), h * tall * q / 16) for q in range(17)]
        tree_ = plate("Cypress", side + [(-x, z) for x, z in reversed(side[1:-1])], mat(color, 1), .01, loc=(foot[0], foot[1] - k * .1, foot[2]))
        for f in range(FRAMES):
            key(tree_, f, rotation_euler=(0, .045 * math.sin(TURN * f / 32 - k * .7), 0))


def boogie():
    """Lines cross the canvas, fields fill in, and then the lines start to dance."""
    world((255, 255, 255), 1)
    h = view()
    ink, red, blue, yellow, grey = [mat(c, 1) for c in ((22, 22, 26), (222, 36, 32), (24, 72, 168), (250, 206, 26), (206, 208, 206))]
    white = mat((248, 244, 234), 1)
    plate("Canvas", [(-5, -6), (5, -6), (5, 6), (-5, 6)], white, .01, loc=(0, 5, 0))
    t = .2
    ups, flats = ([-2.4, .55, 2.75], [-3.4, -1.3, 1.1, 3.5]) if TALL else ([-2.7, -.55, 1.7, 3.0], [-1.9, .35, 2.1])
    fields = [(0, 2, red), (2, 0, blue), (1, 3, yellow), (3, 1, yellow), (0, 0, grey), (2, 2, blue), (1, 1, white), (3, 3, red)]
    xs, zs = [-4.6] + ups + [4.6], [-h / 2 - .6] + flats + [h / 2 + .6]
    n = 0
    for i, j, m in fields:
        if i + 1 >= len(xs) or j + 1 >= len(zs) or m is white:
            continue
        x0, x1, z0, z1 = xs[i], xs[i + 1], zs[j], zs[j + 1]
        side = n % 2
        o = plate("Field", [(0, 0), (x1 - x0, 0), (x1 - x0, z1 - z0), (0, z1 - z0)], m, .01, loc=(x0, 4, z0))
        for f in range(FRAMES):
            v = smooth((f - 9 - n * 3) / 7) or .001
            key(o, f, scale=(v, 1, 1) if side else (1, 1, v))
        n += 1
    for k, x in enumerate(ups):
        o = plate("Line", [(-t, -7), (t, -7), (t, 7), (-t, 7)], ink, .01)
        for f in range(FRAMES):
            key(o, f, location=(x, 3, (14 if k % 2 else -14) * (1 - smooth((f + 5 - k * 3) / 9))))
    for k, z in enumerate(flats):
        o = plate("Line", [(-6, -t), (6, -t), (6, t), (-6, t)], ink, .01)
        for f in range(FRAMES):
            key(o, f, location=((12 if k % 2 else -12) * (1 - smooth((f + 4 - k * 3) / 9)), 3, z))
    rnd = random.Random(2)
    for along, where, low, high in [(0, z, -4.6, 4.6) for z in flats] + [(1, x, -h / 2 - .6, h / 2 + .6) for x in ups]:
        for c in range(5):                                    # little squares that run along the lines
            o = plate("Beat", [(-t, -t), (t, -t), (t, t), (-t, t)], rnd.choice((red, yellow, blue, white, yellow)), .01)
            at, speed = rnd.random(), rnd.choice((-1, 1)) * rnd.choice((2, 3))
            for f in range(FRAMES):
                go = (at + speed * f * .008) % 1
                p = low + (high - low) * go
                on = f >= 25 + c * 4
                key(o, f, location=(where, 2.5, p) if along else (p, 2.5, where), scale=[1 if on else .001] * 3)


def op_art():
    """A flat checkerboard that swells wherever something moves under it."""
    world((0, 0, 0), 0)
    n = Nodes("Op art")
    x, _, z = n.node("SeparateXYZ", n.node("NewGeometry").outputs["Position"]).outputs[:3]
    u, v = x, z
    inside, shade = None, None
    span = 1.55 if TALL else 1.9
    for k, (r, phase) in enumerate(((2.75, 0), (1.9, math.pi))):
        cx = n.clock([span * math.cos(TURN * f / FRAMES + phase) * (1 if TALL else 1.15) for f in range(FRAMES)])
        cz = n.clock([(2.4 if TALL else 1.25) * math.sin(TURN * f / FRAMES + phase) for f in range(FRAMES)])
        dx, dz = n.math("SUBTRACT", x, cx), n.math("SUBTRACT", z, cz)
        d = n.math("DIVIDE", n.math("SQRT", n.math("ADD", n.math("MULTIPLY", dx, dx), n.math("MULTIPLY", dz, dz))), r)
        d = n.math("MINIMUM", d, 1.0)
        pull = n.math("MULTIPLY", n.math("SUBTRACT", n.math("POWER", d, 2.0), 1.0), .68)   # -0.68 in the middle, 0 at the rim
        u = n.math("ADD", u, n.math("MULTIPLY", dx, pull))
        v = n.math("ADD", v, n.math("MULTIPLY", dz, pull))
        here = n.math("LESS_THAN", d, .985)
        inside = here if inside is None else n.math("ADD", inside, n.math("MULTIPLY", here, 2.0))
        fall = n.math("SUBTRACT", 1.0, n.math("MULTIPLY", n.math("POWER", d, 4.0), n.math("MULTIPLY", here, .42)))
        shade = fall if shade is None else n.math("MULTIPLY", shade, fall)
    size = 1.45
    cells = n.math("ADD", n.math("FLOOR", n.math("MULTIPLY", u, size)), n.math("FLOOR", n.math("MULTIPLY", v, size)))
    odd = n.math("GREATER_THAN", n.math("FLOORED_MODULO", cells, 2.0), .5)
    pick = n.math("ADD", n.math("MULTIPLY", n.math("MINIMUM", inside, 2.0), 2.0), odd)
    color = n.ramp(n.math("DIVIDE", n.math("ADD", pick, .5), 6.0), [(0, (248, 242, 228)), (1 / 6, (18, 18, 26)), (2 / 6, (255, 196, 60)), (3 / 6, (214, 40, 60)), (4 / 6, (110, 220, 214)), (5 / 6, (30, 50, 150))], steps=True)
    screen_plane(n.finish(color, shade))


def cut_outs():
    """Scissors and painted paper: leaves in colored panels, and somebody dancing."""
    world((255, 255, 255), 1)
    h = view()
    panel = [(250, 190, 40), (232, 84, 60), (38, 110, 90), (246, 150, 170), (30, 66, 150), (240, 232, 212)]
    nx, nz = (2, 3) if TALL else (3, 2)
    leafs = [(30, 66, 150), (250, 236, 206), (250, 190, 40), (38, 110, 90), (246, 150, 170), (232, 84, 60)]
    w0, h0 = 9 / nx, (h + 1.3) / nz
    for i in range(nx * nz):
        ix, iz = i % nx, i // nx
        cx, cz = (ix - (nx - 1) / 2) * w0, (iz - (nz - 1) / 2) * h0
        plate("Panel", [(-w0 / 2, -h0 / 2), (w0 / 2, -h0 / 2), (w0 / 2, h0 / 2), (-w0 / 2, h0 / 2)], mat(panel[i], 1), .01, loc=(cx, 6, cz))
        if cx == 0:
            continue                                          # room for the dancer
        m, frond = mat(leafs[i], 1), empty("Frond", (cx + (-.55 if cx < 0 else .55 if cx > 0 else 0), 5, cz))
        size = min(w0, h0) * .46
        disc_shape("Stem", size, m, .13, parent=frond, rot=(0, math.pi / 2, 0), thick=.01)
        for q in range(4):
            for side in (-1, 1):
                a = side * .85
                z = -size * .62 + q * size * .42
                r = size * (.4 - .045 * q)
                disc_shape("Lobe", r, m, .34, parent=frond, loc=(side * r * .72, 0, z + r * .55), rot=(0, -side * .72, 0), thick=.01)
        for f in range(FRAMES):
            grow = smooth((f + 4 - i * 2) / 8)
            key(frond, f, rotation_euler=(0, .28 * math.sin(TURN * f / 32 + i * 1.3) + (i % 2) * .5 - .25, 0), scale=[max(.001, grow * (1 + .2 * math.sin(math.pi * grow)))] * 3)
    black = mat((20, 24, 40), 1)
    body = empty("Dancer", (0, 3, 0))
    k = 1.0 if TALL else .82
    part = lambda name, parent, at, r, squash, turn=0: disc_shape(name, r * k, black, squash, parent=parent, loc=(at[0] * k, 0, at[1] * k), rot=(0, turn, 0), thick=.01)
    part("Chest", body, (0, .75), .85, .62, math.pi / 2)
    part("Hips", body, (0, -.15), .68, .8)
    head = empty("Neck", (0, 0, 1.5 * k), parent=body)
    part("Head", head, (0, .42), .42, 1.15)
    heart = disc_shape("Heart", .17 * k, mat((232, 44, 44), 1), parent=body, loc=(-.2 * k, -.2, .95 * k), thick=.01)
    limbs = []
    for side in (-1, 1):
        for name, at, long, wide in (("Arm", (side * .42, 1.2), .82, .27), ("Leg", (side * .32, -.35), 1.02, .3)):
            root = empty(name, (at[0] * k, 0, at[1] * k), parent=body)
            part(name, root, (long * .8, 0), long, wide)
            joint = empty("Joint", (long * 1.6 * k, 0, 0), parent=root)
            part(name, joint, (long * .7, 0), long * .85, wide * .85)
            limbs.append((name, side, root, joint))
    for f in range(FRAMES):
        a = TURN * f / 32
        key(body, f, location=(.35 * math.sin(a), 3, (.1 if TALL else -.05) + .22 * abs(math.sin(a))), rotation_euler=(0, .16 * math.sin(a), 0), scale=[max(.001, smooth((f - 6) / 9))] * 3)
        key(head, f, rotation_euler=(0, -.35 * math.sin(a + .5), 0))
        key(heart, f, scale=[1 + .35 * max(0, math.sin(TURN * f / 10))] * 3)
        for name, side, root, joint in limbs:                 # angles measured from pointing right, upwards
            if name == "Arm":
                up, bend = .75 + .45 * math.sin(a + side), .5 + .45 * math.sin(a * 1 + side * 2)
            else:
                up, bend = -1.15 + .3 * math.sin(a + (0 if side > 0 else math.pi)), -.45 - .35 * math.sin(a + (0 if side > 0 else math.pi))
            key(root, f, rotation_euler=(0, -(up if side > 0 else math.pi - up), 0))
            key(joint, f, rotation_euler=(0, -side * bend, 0))


def koi():
    """Two fish circling in a pond."""
    world((255, 255, 255), .75)
    light("SUN", (-5, -12, 8), (0, 0, 0), 1.5)
    h = view()
    plate("Water", [(-7, -8), (7, -8), (7, 8), (-7, 8)], mat((28, 104, 118), 0, 1), .01, loc=(0, 2.2, 0))
    rnd = random.Random(9)
    circle = (2.1, 2.7) if TALL else (2.5, 1.75)
    wide = [.2, .36, .46, .5, .5, .47, .42, .36, .29, .22, .16, .12]
    coats = [((250, 246, 236), (240, 96, 36), {1, 2, 5, 6, 9}), ((246, 120, 40), (250, 246, 236), {3, 4, 8})]
    for k, (base, patch, spots) in enumerate(coats):
        a0 = k * math.pi
        rows = []
        for q, r in enumerate(wide):
            o = ball("Body", r * 1.12, mat(patch if q in spots else base, 0, .7), 2)
            o.scale.y = .5
            rows.append(o)
        fins = [plate("Fin", [(0, 0), (side * .85, -.35), (side * .75, -.7), (side * .2, -.45)], mat(base, 0, .8), .03) for side in (-1, 1)]
        tail = plate("Tail", [(0, .1), (.5, -.95), (.12, -.7), (-.12, -.7), (-.5, -.95)], mat(patch, 0, .8), .03)
        eyes = [ball("Eye", .085, mat((20, 20, 30), 1), 1) for _ in (0, 1)]
        def spot(s, f):
            """Where the spine is, s behind the nose."""
            a = a0 + TURN * f / FRAMES - s / 2.4
            sway = .05 + .07 * s
            off = sway * math.sin(s * 2.0 - TURN * f / 10.667)
            return Vector(((circle[0] + off) * math.cos(a), 0, (circle[1] + off) * math.sin(a)))
        for f in range(FRAMES):
            head_ = lambda s: (lambda d: math.atan2(d.x, d.z))(spot(s - .1, f) - spot(s + .1, f))
            for q, o in enumerate(rows):
                key(o, f, location=spot(q * .27, f))
            t = head_(.9)
            for side, fin in zip((-1, 1), fins):
                key(fin, f, location=spot(.85, f) + Vector((side * .3 * math.cos(t), .1, -side * .3 * math.sin(t))), rotation_euler=(0, t + side * .25 * math.sin(TURN * f / 16), 0))
            key(tail, f, location=spot(12 * .27 - .15, f) + Vector((0, .05, 0)), rotation_euler=(0, head_(3.1) + .3 * math.sin(TURN * f / 10.667 + 1), 0))
            t = head_(.2)
            for side, eye in zip((-1, 1), eyes):
                key(eye, f, location=spot(.12, f) + Vector((side * .24 * math.cos(t), -.2, -side * .24 * math.sin(t))))
    pads = [(-3.2, h * .4, 1.25, 1), (3.3, -h * .39, 1.45, 2.4), (3.4, h * .44, .75, 4), (-3.5, -h * .44, .85, 5)]
    for i, (x, z, r, turn) in enumerate(pads):
        pad = disc_shape("Pad", r, mat(((82, 160, 84), (58, 136, 84))[i % 2], 0, .9), arc=(16, 344), thick=.06, loc=(x, -1.2, z))
        for f in range(FRAMES):
            key(pad, f, location=(x + .1 * math.sin(TURN * f / FRAMES + i), -1.2, z + .1 * math.cos(TURN * f / FRAMES + i)), rotation_euler=(0, turn + .12 * math.sin(TURN * f / FRAMES + i), 0))
    for i in range(2):                                        # a lotus on a pad
        for q in range(8):
            disc_shape("Petal", .42 - .13 * i, mat(((250, 170, 196), (255, 226, 232))[i], 0, .8), .42, parent=None, loc=(pads[1][0] - .15 + .3 * math.cos(q * math.pi / 4 + i * .4), -1.35 - i * .1, pads[1][1] + .15 + .3 * math.sin(q * math.pi / 4 + i * .4)), rot=(0, -(q * math.pi / 4 + i * .4), 0), thick=.02)
    ball("Heart", .13, mat((252, 206, 70), 1), 1, loc=(pads[1][0] - .15, -1.6, pads[1][1] + .15))
    line = mat((150, 214, 214), 1)
    for i, (x, z, start) in enumerate(((0, 0, 0), (-1.2, h * .3, 22), (1.4, -h * .2, 42))):
        for q in range(2):
            r = ring("Ripple", 1, .075, line, n=40, loc=(x, 1.9, z))
            for f in range(FRAMES):
                t = ((f - start - q * 6) % FRAMES) / 26
                key(r, f, scale=[.15 + 1.9 * t if t < 1 else .001] * 3)


def threads():
    """A string sculpture, winding and unwinding."""
    world((0, 0, 0), 0)
    tall = 3.9 if TALL else 2.6
    for k, (r, n, colors, way) in enumerate(((3.05 if TALL else 3.4, 40, ((255, 190, 70), (255, 116, 84), (236, 60, 130)), 1), (1.5, 24, ((90, 226, 230), (90, 130, 255)), -1))):
        for part, color in enumerate(colors):
            c = bpy.data.curves.new("Threads", "CURVE")
            c.dimensions, c.bevel_depth, c.bevel_resolution = "3D", .036, 0
            c.materials.append(mat(color, 1))
            mine = [i for i in range(n) if i * len(colors) // n == part]
            lines = []
            for i in mine:
                s = c.splines.new("POLY")
                s.points.add(1)
                lines.append((i, s))
            add("Threads", c)
            for f in range(FRAMES):
                twist = way * (1.15 + 1.25 * math.sin(TURN * f / FRAMES - 1.2))
                spin = way * TURN * f / FRAMES / 4 * (1 if k == 0 else 2)
                for i, s in lines:
                    a = TURN * i / n + spin
                    for p, z, b in ((s.points[0], -tall, a - twist), (s.points[1], tall, a + twist)):
                        p.co = (r * math.cos(b), r * math.sin(b), z, 1)
                        p.keyframe_insert("co", frame=f)
        for z in (-tall, tall):
            lathe("Hoop", [(r - .05, z - .07), (r + .07, z - .07), (r + .07, z + .07), (r - .05, z + .07)], mat((250, 240, 220), 1), n=56)
    ball("Heart", .5, mat((255, 250, 230), 1), 3)
    camera((0, -40, 13), (0, 0, 0), 12.4 if TALL else 14.4)


def bloom():
    """A flower of cut paper that keeps opening."""
    world((255, 255, 255), .62)
    light("SUN", (-5, -10, 8), (0, 0, 0), 2.1, (255, 246, 232))
    view()
    plate("Ground", [(-7, -8), (7, -8), (7, 8), (-7, 8)], mat((22, 66, 70), 0, 1), .01, loc=(0, 7, 0))
    colors = [(120, 30, 90), (190, 40, 110), (236, 74, 116), (250, 124, 110), (253, 172, 112), (255, 214, 130), (255, 240, 186)]
    n = 9
    side = [(.27 * math.sin(math.pi * q / 12) ** .75 * (1 + .25 * math.sin(math.pi * (q / 12) ** 2)), q / 12) for q in range(13)]
    for i in range(14):                                       # each ring grows out from the middle and leaves at the edge
        whorl = empty("Whorl")
        color = colors[i % 7]
        lit, dark = mat(color, 0, .9), mat(tuple(int(v * .8) for v in color), 0, .9)
        for q in range(n):
            spoke = empty("Spoke", rot=(0, TURN * q / n + (i % 2) * math.pi / n, 0), parent=whorl)
            petal = empty("Petal", rot=(-.22, 0, 0), parent=spoke)
            plate("Half", [(0, 0)] + side[1:], lit, .015, parent=petal)
            plate("Half", [(0, 0)] + [(-x, z) for x, z in side[1:]], dark, .015, parent=petal)
        for f in range(FRAMES):
            t = (i / 14 + f / FRAMES * .5) % 1
            key(whorl, f, location=(0, 5.6 * t - .6, 0), rotation_euler=(0, .9 * t, 0), scale=[.02 + 7.6 * t ** 1.35] * 3)
    for q in range(13):
        a = q * 2.4
        ball("Seed", .15, mat((90, 40, 60) if q % 3 else (255, 200, 60), 1), 1, loc=(.12 * math.sqrt(q) * math.cos(a), -1.5, .12 * math.sqrt(q) * math.sin(a)))


def stairs():
    """A ball on its way down stairs without an end."""
    world((255, 236, 240), .75)
    light("SUN", (-3, -9, 9), (0, 0, 0), 1.9, (255, 244, 226))
    step, loop = 1.25, 8
    pink, rose, sand, teal, plum = [mat(c, 0, .9) for c in ((250, 178, 170), (238, 128, 140), (255, 222, 178), (92, 170, 176), (92, 62, 120))]
    for i in range(-14, 22):
        q = i % loop
        x, z = i * step, -i * step * .62
        box("Step", (step, 3.2, 16), sand if q % 2 else pink, loc=(x, 0, z - 8))
        if q in (1, 5):                                       # doorways in the wall
            plate("Door", [(-.42, 0), (.42, 0), (.42, 1.2)] + [(.42 * math.cos(a * math.pi / 8), 1.2 + .42 * math.sin(a * math.pi / 8)) for a in range(1, 8)] + [(-.42, 1.2)], plum, .02, loc=(x, -1.62, z - 3.2))
        if q == 3:
            cyl("Column", .3, 2.6, teal, n=12, loc=(x, 1.2, z + 1.3))
            ball("Cap", .5, rose, 2, loc=(x, 1.2, z + 2.9))
        if q == 6:
            box("Tower", (2.2, 2.2, 20), rose, loc=(x + .3, 3.6, z - 5.6))
            lathe("Roof", [(1.7, z + 4.4), (0, z + 6.6)], teal, n=4, smooth=False, loc=(x + .3, 3.6, 0), rot=(0, 0, math.pi / 4))
            plate("Window", [(-.3, 0), (.3, 0), (.3, .7), (0, 1.0), (-.3, .7)], plum, .02, loc=(x + .3, 2.48, z + 2.4))
        if q == 0:
            box("Block", (1.6, 1.6, 20), teal, loc=(x, -3.4, z - 14.6))
            ball("Tree", .85, mat((60, 130, 120), 0, .9), 2, smooth=False, loc=(x, -3.4, z - 3.8))
    red = ball("Ball", .62, mat((232, 60, 50), 0, .4), 3)
    ring_ = lathe("Stripe", [(.61, -.13), (.635, 0), (.61, .13)], mat((255, 246, 230), 0, .5), n=24, parent=red)
    cam = camera((14, -30, 17), (0, 0, 0), 14.2 if TALL else 19)
    home = cam.location.copy()
    for f in range(FRAMES):
        t = f / 8
        i, u = int(t), t % 1
        x = (i + u) * step
        z = -i * step * .62 + .62 + 1.75 * u - (1.75 + step * .62) * u * u
        squash = 1 - .28 * max(0, 1 - min(u, 1 - u) * 7)
        key(red, f, location=(x, -.75, z - .62 * (1 - squash)), rotation_euler=(0, x * 1.4, 0), scale=(1, 1, 1))
        key(cam, f, location=home + Vector((t * step, 0, -t * step * .62)))


def bar(name, wide, tall, m, **where):
    """A strip with round ends."""
    r = tall / 2
    rim = [((wide / 2 - r) * (1 if abs(a) < 90 else -1) + r * math.cos(math.radians(a)), r * math.sin(math.radians(a))) for a in (-90 + .1, -60, -30, 0, 30, 60, 90 - .1, 90.1, 120, 150, 180, -150, -120, -90.1)]
    return plate(name, rim, m, .01, **where)


def fuji():
    """The mountain as a woodblock print, with blossom coming down."""
    world((0, 0, 0), 0)
    h = view()
    disc_shape("Sun", 1.25, mat((252, 238, 206), 1), loc=(1.7 if TALL else 2.1, 8, h * .27))
    base, peak = -h * .3, h * (.18 if TALL else .24)
    side = lambda x: base + (peak - base) * (max(0, 1 - abs(x) / 5.4) ** 1.75)
    xs = [-5.4 + 10.8 * q / 60 for q in range(61)]
    body = [(x - .5, min(side(x), peak - .16 - .06 * math.sin(x * 9))) for x in xs]
    plate("Foot", body + [(6, -8), (-6, -8)], mat((44, 84, 86), 1), .01, loc=(0, 6, 0))
    cut = lambda low, wave: [(x - .5, z) for x, z in ((x, min(side(x), peak - .16 - .06 * math.sin(x * 9))) for x in xs) if z > low]
    for low, color, y, seed in ((base + (peak - base) * .26, (186, 72, 52), 5.8, 1), (base + (peak - base) * .68, (250, 246, 238), 5.6, 2)):
        edge = cut(low, 0)
        x0, x1 = edge[0][0], edge[-1][0]
        n, rnd = (13, 9)[seed - 1], random.Random(seed)
        teeth = [(x1 + (x0 - x1) * q / n, low + (.42 if q % 2 else -.3) * rnd.uniform(.7, 1.3) * (1 if 0 < q < n else 0)) for q in range(n + 1)]
        plate("Slope", edge + teeth, mat(color, 1), .01, loc=(0, y, 0))
    for i, (x, z, wide, color) in enumerate(((-2.6, h * .33, 3.4, (252, 238, 206)), (2.8, h * .1, 3.2, (252, 238, 206)), (-2.9, h * .04, 2.6, (246, 200, 170)), (1.4, h * .42, 2.2, (246, 200, 170)))):
        for q in range(2):
            o = bar("Cloud", wide * (1 - .35 * q), .24, mat(color, 1), loc=(0, 5 + i * .02, 0))
            for f in range(FRAMES):
                key(o, f, location=(x + q * .7 + (1 if i % 2 else -1) * (.9 - 1.8 * f / FRAMES), 5 + i * .02 - q * .01, z - q * .24))
    for q in range(6):                                        # the lake
        o = bar("Water", 9 - q * .4, .14, mat(((130, 178, 176), (78, 130, 138))[q % 2], 1))
        for f in range(FRAMES):
            key(o, f, location=(.5 * math.sin(TURN * f / FRAMES + q), 4, -h * .34 - q * h * .032))
    wood, pink, pale = mat((52, 34, 44), 1), mat((244, 150, 170), 1), mat((255, 214, 220), 1)
    branch = empty("Branch", (4.6, 1, h * .5))
    joints = [(0, 0), (-1.5, -.55), (-2.7, -.7), (-3.9, -1.25), (-5.0, -1.3)]
    for q, (a, b) in enumerate(zip(joints, joints[1:])):
        rod("Wood", (a[0], 0, a[1]), (b[0], 0, b[1]), .19 - .035 * q, wood, 6, branch)
    rod("Twig", (-1.5, 0, -.55), (-2.3, 0, -1.7), .07, wood, 6, branch)
    rod("Twig", (-2.7, 0, -.7), (-3.5, 0, .1), .07, wood, 6, branch)
    for i, (x, z) in enumerate(((-.6, -.6), (-1.5, -.4), (-2.3, -1.7), (-2.8, -.9), (-3.5, .05), (-3.9, -1.3), (-5.0, -1.3), (-1.9, -1.2), (-4.5, -1.0))):
        for q in range(5):
            a = q * TURN / 5 + i
            disc_shape("Petal", .24, pink if (i + q) % 3 else pale, thick=.01, n=10, parent=branch, loc=(x + .22 * math.cos(a), -.3 - .01 * q, z + .22 * math.sin(a)))
        disc_shape("Heart", .1, mat((252, 238, 206), 1), thick=.01, n=8, parent=branch, loc=(x, -.5, z))
    for f in range(FRAMES):
        key(branch, f, rotation_euler=(0, .035 * math.sin(TURN * f / 32), 0))
    rnd = random.Random(6)
    for i in range(17):
        x, z, speed, turn = rnd.uniform(-3, 6), rnd.uniform(0, 1), rnd.choice((1, 1, 2)), rnd.uniform(0, 6)
        o = disc_shape("Falling", .17, pink if i % 3 else pale, .6, thick=.01, n=10)
        for f in range(FRAMES):
            t = (z + speed * f / FRAMES) % 1
            key(o, f, location=(x - 2.6 * t + .35 * math.sin(TURN * t * 2 + turn), .5, h * .56 - (h * 1.12) * t), rotation_euler=(0, turn + TURN * t * 2, 0))


def pop_art():
    """Just the radio, turning. finish_3d.py prints it four times."""
    world((80, 80, 80), .5)
    light("SUN", (-6, -8, 7), (0, 0, 0), 3.4)
    spot = empty("Radio")
    handheld(spot)
    mast = next(o for o in S.collection.all_objects if o.name.startswith("Antenna"))
    mast.scale.z, mast.location.z = .5, 5.4
    for f in range(FRAMES):
        a = TURN * f / FRAMES
        key(spot, f, rotation_euler=(0, 0, .55 * math.sin(a) + .003 * f))
    camera((0, -40, 5), (0, 0, 3.05), 7.6 if TALL else 12.2)


def zen():
    """Raked sand, with the lines flowing round the stones."""
    world((255, 255, 255), .7)
    light("SUN", (-6, -8, 7), (0, 0, 0), 1.8)
    n = Nodes("Zen")
    x, _, z = n.node("SeparateXYZ", n.node("NewGeometry").outputs["Position"]).outputs[:3]
    stones = [(-1.2, 2.0, 1.0, 2.35), (1.7, -2.3, .75, 1.9)] if TALL else [(-1.9, .5, .95, 2.3), (2.2, -1.0, .7, 1.75)]
    drift = n.clock([-.5 * f / 16 for f in range(FRAMES)])
    wave = n.math("MULTIPLY", n.math("SINE", n.math("MULTIPLY", x, .9)), .22)
    lines = n.math("MULTIPLY", n.math("ADD", z, wave), 1.75)
    shade = None
    for k, (sx, sz, r, reach) in enumerate(stones):
        dx, dz = n.math("SUBTRACT", x, sx), n.math("SUBTRACT", z, sz)
        d = n.math("SQRT", n.math("ADD", n.math("MULTIPLY", dx, dx), n.math("MULTIPLY", dz, dz)))
        far = n.clock([r + (reach - r) * smooth((f - 4 - k * 10) / 26) for f in range(FRAMES)])
        inside = n.math("LESS_THAN", d, far)
        rings = n.math("ADD", n.math("MULTIPLY", d, 1.75), drift)
        lines = n.math("ADD", n.math("MULTIPLY", lines, n.math("SUBTRACT", 1.0, inside)), n.math("MULTIPLY", rings, inside))
        ex, ez = n.math("SUBTRACT", dx, .32), n.math("ADD", dz, .3)
        under = n.math("LESS_THAN", n.math("SQRT", n.math("ADD", n.math("MULTIPLY", ex, ex), n.math("MULTIPLY", ez, ez))), r * 1.02)
        shade = under if shade is None else n.math("MAXIMUM", shade, under)
    rows = n.math("ADD", n.math("MULTIPLY", n.math("SINE", n.math("MULTIPLY", lines, TURN)), .5), .5)
    color = n.ramp(rows, [(0, (176, 150, 122)), (.3, (212, 188, 156)), (.6, (238, 220, 190)), (.9, (252, 242, 220))])
    screen_plane(n.finish(color, n.math("SUBTRACT", 1.0, n.math("MULTIPLY", shade, .5))))
    grey, dark, moss = mat((112, 116, 124), 0, .9), mat((78, 82, 94), 0, .9), mat((92, 138, 70), 0, 1)
    for k, (sx, sz, r, _) in enumerate(stones):
        for q, (ox, oz, rr, m) in enumerate(((0, 0, r, grey), (r * .75, -r * .35, r * .5, dark))):
            o = ball("Stone", rr, m, 2, smooth=False, loc=(sx + ox, -.4 - q * .1, sz + oz))
            o.scale, o.rotation_euler = (1.05, .6, .86), (0, .4 + k, 0)
        o = ball("Moss", r * .5, moss, 2, smooth=False, loc=(sx - r * .3, -.4 - r * .42, sz + r * .3))
        o.scale.y = .5
    red = [mat((214, 62, 40), 0, .8), mat((240, 130, 50), 0, .8)]
    star = [(.62 * r * math.cos(math.radians(a)), .62 * r * math.sin(math.radians(a))) for a, r in ((-86, 1.1), (-60, .3), (-28, .62), (-12, .4), (22, 1.0), (48, .48), (90, 1.15), (132, .48), (158, 1.0), (192, .4), (208, .62), (240, .3), (266, 1.1))]
    for i, (x0, z0, start) in enumerate(((2.5, 3.4, 0), (-2.6, -3.0, 20), (.6, .1, 38)) if TALL else ((.3, 1.6, 0), (-3.1, -1.9, 20), (3.2, 1.7, 38))):
        leaf = plate("Maple", star, red[i % 2], .03)
        for f in range(FRAMES):                               # a leaf comes down and lies still, more or less
            t = smooth((f - start) / 22)
            key(leaf, f, location=(x0 + (1 - t) * (3 + math.sin(f * .4)), -1 - 5 * (1 - t), z0 + (1 - t) * 7), rotation_euler=((1 - t) * math.sin(f * .5), i + (1 - t) * 4 + .02 * math.sin(f), 0))


def jellyfish():
    """Slow lanterns of the deep."""
    world((0, 0, 0), 0)
    h, rnd = view(), random.Random(7)
    tints = [((60, 20, 110), (150, 50, 190), (255, 120, 210), (255, 220, 240)), ((14, 50, 120), (20, 130, 190), (90, 230, 230), (220, 255, 246)), ((110, 30, 60), (220, 80, 70), (255, 170, 90), (255, 240, 200))]
    who = [(-.7, .16, 1.55, 0, 2), (2.2, -.2, .95, 1, 5), (-2.6, -.3, .7, 2, 6)] if TALL else [(-1.7, .14, 1.25, 0, 2), (1.9, .0, .95, 1, 4), (3.3, .28, .55, 2, 7)]
    for k, (x, z, size, tint, y) in enumerate(who):
        n = Nodes(f"Jelly {tint}")
        edge = n.node("LayerWeight", .45).outputs["Facing"]
        bell = n.finish(n.ramp(edge, [(0, tints[tint][0]), (.3, tints[tint][1]), (.62, tints[tint][2]), (.85, tints[tint][3])]))
        body = empty("Jelly")
        dome = lathe("Bell", [(math.sin(a) * (1 + .12 * (a > 1.4)), math.cos(a) * .95) for a in [math.pi * .56 * q / 14 for q in range(15)]] + [(.8, -.02), (.3, .3), (0, .42)], bell, n=28, parent=body)
        for q in range(5):
            a = q * TURN / 5
            ball("Mark", .13, mat(tints[tint][3], 1), 1, parent=dome, loc=(.45 * math.cos(a), .45 * math.sin(a) - .1, .72))
        count = 7
        c = bpy.data.curves.new("Tentacles", "CURVE")
        c.dimensions, c.bevel_depth, c.bevel_resolution = "3D", .055, 1
        c.materials.append(mat(tints[tint][2], 1))
        c2 = c.copy()
        c2.materials.clear()
        c2.materials.append(mat(tints[tint][1], 1))
        c2.bevel_depth = .12
        lines = []
        for q in range(count):
            for curve, long, spread in ((c, 2.9, .85), (c2, 1.7, .3)):
                if curve is c2 and q > 2:
                    continue
                s = curve.splines.new("POLY")
                s.points.add(9)
                lines.append((s, q, long, spread, 3 if curve is c2 else count))
        add("Tentacles", c, parent=body)
        add("Arms", c2, parent=body)
        phase = k * 1.9
        for f in range(FRAMES):
            a = TURN * f / 21.333 + phase
            beat = math.sin(a) + .25 * math.sin(2 * a)
            key(dome, f, scale=(1 + .15 * beat, 1 + .15 * beat, 1 - .13 * beat))
            key(body, f, location=(x + .3 * math.sin(TURN * f / FRAMES + phase), y, z * h + (f / FRAMES - .5) * 1.5 - .16 * math.sin(a + .9)), rotation_euler=(0, .14 * math.sin(TURN * f / FRAMES + phase + 1), 0), scale=[size] * 3)
            for s, q, long, spread, many in lines:
                at = (q / (many - 1) - .5) * 2 * spread
                for p in range(10):
                    v = p / 9
                    point = s.points[p]
                    point.co = (at * (1 + .15 * beat * (1 - v)) * (1 - .35 * v) + .3 * v * math.sin(v * 5 - a + q * .7), .2 * math.cos(q * 2), .02 - long * v * (1 + .08 * math.sin(q * 3)), 1)
                    point.keyframe_insert("co", frame=f)
    glow = [mat((90, 200, 230), 1), mat((40, 100, 170), 1)]
    for i in range(34):
        x, z, r, speed = rnd.uniform(-4.4, 4.4), rnd.random(), rnd.choice((.045, .06, .08)), rnd.choice((1, 1, 2))
        o = ball("Plankton", r, glow[i % 2], 1)
        for f in range(FRAMES):
            key(o, f, location=(x + .15 * math.sin(TURN * f / FRAMES + i), 8, h * (.6 - 1.2 * ((z + speed * f / FRAMES) % 1))))


def golden_tree():
    """A tree of gold spirals, after Klimt."""
    world((0, 0, 0), 0)
    h = view()
    gold, pale, bronze = mat((246, 190, 66), 1), mat((255, 232, 150), 1), mat((186, 116, 40), 1)
    foot = -h * .52
    def curl(at, heading, long, bend, tight, thick, m, start, last, y=0):
        """A line that winds up into a spiral as it goes."""
        c = bpy.data.curves.new("Curl", "CURVE")
        c.dimensions, c.bevel_depth, c.bevel_resolution, c.use_fill_caps = "3D", thick, 1, True
        n = 160
        s = c.splines.new("POLY")
        s.points.add(n)
        x, z, a = at[0], at[1], heading
        for q in range(n + 1):
            s.points[q].co = (x, 0, z, 1)
            s.points[q].radius = 1 - .55 * q / n
            step, v = long / n, q / n
            a += (bend + tight * v ** 3) * step
            x, z = x + math.cos(a) * step, z + math.sin(a) * step
        c.materials.append(m)
        o = add("Curl", c, (0, y, 0))
        for f in range(FRAMES):
            c.bevel_factor_end = max(.001, smooth((f - start) / last))
            c.keyframe_insert("bevel_factor_end", frame=f)
        return x, z
    up = math.pi / 2
    trunk = h * .36
    curl((-.35, foot), up - .1, trunk, .06, 0, .36, gold, -3, 14, .3)
    curl((.3, foot), up + .12, trunk, -.08, 0, .28, bronze, -2, 14, .4)
    top = foot + trunk
    ends = []
    size = 1 if TALL else .8                                  # everything about a spiral scales with it
    for i, (z, heading, long, bend, tight, thick) in enumerate((
            (top - .2, up + 1.0, 7.6, .16, 6.4, .17), (top - .2, up - 1.0, 7.6, -.16, -6.4, .17), (top, up + .42, 9.2, .06, 5.4, .16), (top, up - .42, 9.2, -.06, -5.4, .16),
            (top - .7, up + 1.35, 5.2, -.06, -7.6, .14), (top - .7, up - 1.35, 5.2, .06, 7.6, .14), (top, up + .1, 7.4, -.1, -6.6, .14), (top + .1, up + .75, 5.4, .1, 7.4, .12), (top + .1, up - .75, 5.4, -.1, -7.4, .12))):
        ends.append(curl((0, z), heading, long * size, bend / size, tight / size, thick, (gold, pale)[i % 2] if i < 6 else bronze, 8 + i * 2, 26, -.1 * i))
    eye = [mat((250, 246, 230), 1), mat((36, 110, 150), 1), mat((20, 18, 34), 1)]
    for i, (x, z) in enumerate(ends):
        spot = empty("Eye", (x, -1.5, z))
        for q, (r, squash) in enumerate(((.3, 1), (.19, 1), (.09, 1))):
            disc_shape("Eye", r, eye[q], squash, thick=.01, parent=spot, loc=(0, -.02 * q, 0))
        for f in range(FRAMES):
            t = smooth((f - 30 - i * 3) / 6)
            key(spot, f, scale=[max(.001, t * (1 + .14 * math.sin(f * .35 + i)))] * 3)
    rnd = random.Random(8)
    for i in range(26):                                       # the ground, set with tiles
        x = rnd.uniform(-4.2, 4.2)
        z = foot + rnd.uniform(.0, h * .11)
        m = [gold, eye[1], mat((206, 60, 70), 1), pale, mat((60, 140, 90), 1)][i % 5]
        o = disc_shape("Flower", .24, m, thick=.01, n=12, loc=(x, -2, z)) if i % 2 else plate("Tile", [(-.24, -.18), (.24, -.18), (0, .28)], m, .01, loc=(x, -2, z))
        for f in range(FRAMES):
            key(o, f, scale=[max(.001, smooth((f - i * .7) / 6) * (1 + .22 * math.sin(f * .3 + i * 2)))] * 3)


def deco():
    """Gold rays, a tower and searchlights: 1930."""
    world((0, 0, 0), 0)
    h = view()
    night, teal, gold, pale, rust, ink = [mat(c, 1) for c in ((16, 30, 46), (24, 70, 84), (236, 180, 76), (255, 230, 164), (190, 96, 50), (10, 16, 28))]
    foot = -h * .32
    rays = empty("Rays", (0, 8, foot))
    n = 28
    for q in range(n):
        a, b = TURN * q / n, TURN * (q + .5) / n
        plate("Ray", [(0, 0), (12 * math.cos(a), 12 * math.sin(a)), (12 * math.cos(b), 12 * math.sin(b))], teal if q % 2 else rust, .01, parent=rays)
    for f in range(FRAMES):
        key(rays, f, rotation_euler=(0, TURN * f / FRAMES / 7, 0))
    plate("Night", [(-6, -8), (6, -8), (6, 8), (-6, 8)], night, .01, loc=(0, 9, 0))
    for q in range(4):                                        # hoops of light spread from behind the tower
        o = ring("Hoop", 1, .035, gold, n=60, loc=(0, 7, foot))
        for f in range(FRAMES):
            t = (q / 4 + f / FRAMES) % 1
            key(o, f, scale=[.4 + 8.4 * t] * 3)
    for k, side_ in enumerate((-1, 1)):
        beam = empty("Beam", (side_ * 3.1, 6, -h * .42))
        plate("Beam", [(-.08, 0), (.08, 0), (.9, 12), (-.9, 12)], pale, .01, parent=beam)
        for f in range(FRAMES):
            key(beam, f, rotation_euler=(0, -side_ * (.42 + .3 * math.sin(TURN * f / FRAMES + k * 1.4)), 0))
    tower = empty("Tower")
    s = 1.0 if TALL else .72
    tiers = [(1.55, 0, 2.6), (1.2, 2.6, 2.0), (.86, 4.6, 1.3)]
    for q, (w, z, tall) in enumerate(tiers):
        y = 4 - q * .01
        plate("Edge", [(-w - .1, z), (w + .1, z), (w + .1, z + tall + .1), (-w - .1, z + tall + .1)], gold, .01, parent=tower, loc=(0, y + .1, 0))
        plate("Tier", [(-w, z), (w, z), (w, z + tall), (-w, z + tall)], ink, .01, parent=tower, loc=(0, y, 0))
        for c in range(5 - q):
            x = (c - (4 - q) / 2) * w * 2 / (5 - q)
            plate("Rib", [(x - .07, z), (x + .07, z), (x + .07, z + tall - .25), (x - .07, z + tall - .25)], pale if c % 2 else gold, .01, parent=tower, loc=(0, y - .1, 0))
    for q in range(4):                                        # the crown: arch in arch
        r = .86 - .2 * q
        disc_shape("Crown", r, (gold, ink, pale, ink)[q], 1.5, arc=(0, 180), thick=.01, parent=tower, loc=(0, 3.8 - q * .1, 5.9))
    plate("Spire", [(-.12, 7.0), (.12, 7.0), (0, 9.0)], pale, .01, parent=tower, loc=(0, 3.9, 0))
    for f in range(FRAMES):
        t = 1 - (1 - min(1, f / 26)) ** 3
        key(tower, f, location=(0, 0, foot - .9 - 9 * s * (1 - t)), scale=(s, 1, s))
    rnd = random.Random(3)
    for i in range(11):                                       # the rest of town
        x, tall = -4.6 + i * .92, rnd.uniform(.5, 1.7) * (1 if TALL else .6)
        plate("Block", [(-.44, -4), (.44, -4), (.44, tall), (.2, tall), (.2, tall + .3), (-.2, tall + .3), (-.2, tall), (-.44, tall)], night if i % 2 else ink, .01, loc=(x, 2 - .01 * i, -h * .42))
        for q in range(3):
            o = plate("Window", [(-.08, -.08), (.08, -.08), (.08, .08), (-.08, .08)], gold, .01, loc=(x + rnd.uniform(-.25, .25), 1.5, -h * .42 + rnd.uniform(-.5, tall - .2)))
            blink = rnd.randrange(8, 56)
            for f in (0, blink, blink + 1):
                key(o, f, scale=[1 if f > blink or q == 0 else .001] * 3)


def circles():
    """Squares with rings in them, always one more ring."""
    world((0, 0, 0), 0)
    h = view()
    colors = [(232, 64, 48), (250, 190, 50), (40, 90, 170), (246, 236, 214), (70, 164, 140), (240, 130, 60), (110, 50, 110), (150, 200, 226), (30, 34, 60), (244, 150, 170)]
    nx, nz = (3, 4) if TALL else (5, 4)
    w, t = 8.05 / nx, h * 1.005 / nz
    rnd = random.Random(5)
    for ix in range(nx):
        for iz in range(nz):
            cx, cz = (ix - (nx - 1) / 2) * w, (iz - (nz - 1) / 2) * t
            set_ = rnd.sample(colors, 6)
            plate("Square", [(-w / 2, -t / 2), (w / 2, -t / 2), (w / 2, t / 2), (-w / 2, t / 2)], mat(set_[5], 1), .001, loc=(cx, 1, cz))
            bumps = [rnd.uniform(-.05, .05) for _ in range(4)]
            late = (ix + iz) * .06
            for q in range(4):
                rim = [(math.cos(TURN * a / 36) * (1 + bumps[q] * math.sin(TURN * a / 18 + q)), math.sin(TURN * a / 36) * (1 + bumps[q] * math.cos(TURN * a / 12 + q))) for a in range(36)]
                o = plate("Ring", rim, mat(set_[q], 1), .001)
                for f in range(FRAMES):
                    v = (q / 4 + f / FRAMES * (1 if (ix + iz) % 2 else 1.5) + late) % 1
                    size = min(w, t) * .47 * min(1, .02 + v * 1.32)
                    key(o, f, location=(cx, 0 + v * .5, cz), scale=(size, 1, size))


def lanterns():
    """Paper lanterns going up from a lake at night."""
    world((0, 0, 0), 0)
    h, rnd = view(), random.Random(14)
    shore = -h * .2
    n = Nodes("Lantern")
    z = n.node("SeparateXYZ", n.node("TexCoord").outputs["Object"]).outputs[2]
    lit = n.finish(n.ramp(n.math("ADD", n.math("MULTIPLY", z, .8), .5), [(0, (255, 250, 200)), (.3, (255, 206, 90)), (.62, (250, 130, 50)), (1, (190, 60, 50))]))
    n = Nodes("Reflection")
    z = n.node("SeparateXYZ", n.node("TexCoord").outputs["Object"]).outputs[2]
    dim = n.finish(n.ramp(n.math("ADD", n.math("MULTIPLY", z, .8), .5), [(0, (190, 130, 90)), (.5, (140, 70, 80)), (1, (80, 40, 80))]))
    shape = [(.34, -.6), (.42, -.3), (.5, .1), (.5, .4), (.36, .6), (0, .68)]
    for i in range(21):
        x, size, late, y = rnd.uniform(-3.9, 3.9), rnd.choice((.34, .46, .6, .8, 1.0)), rnd.random(), 0
        speed = .5 + size * .55
        y = 6 - size * 4
        a, b = lathe("Lantern", shape, lit, n=8, smooth=False), lathe("Reflection", shape, dim, n=8, smooth=False)
        for f in range(FRAMES):
            up = (late + speed * f / FRAMES * .7) % 1
            sway = .22 * math.sin(TURN * f / FRAMES + i)
            high = (up * 1.45 - .02) * h * .8
            grow = smooth(up / .08)
            key(a, f, location=(x + sway + up * .5, y, shore + .3 + high), rotation_euler=(0, .12 * math.sin(TURN * f / FRAMES + i + 1), 0), scale=[max(.001, size * grow)] * 3)
            key(b, f, location=(x + sway + up * .5 + .1 * math.sin(f * .5 + i), 6.5, shore - .2 - high * .5), scale=(size * grow or .001, size, size * .8 * grow or .001))
    hills = lambda q, amp, seed: [(-5 + 10 * v / 40, amp * (.5 + .5 * math.sin(v * .33 + seed)) * (.7 + .3 * math.sin(v * .8 + seed))) for v in range(41)]
    for amp, color, y in ((1.7, (40, 34, 84), 9), (1.0, (24, 22, 58), 8.6)):
        top = hills(0, amp, amp)
        plate("Hills", top + [(5, 0), (-5, 0)], mat(color, 1), .01, loc=(0, y, shore))
    plate("Lake", [(-6, 0), (6, 0), (6, -8), (-6, -8)], mat((18, 20, 54), 1), .01, loc=(0, 8, shore))
    for i in range(12):
        o = bar("Glint", rnd.uniform(.8, 2), .07, mat((52, 48, 106), 1))
        x, z = rnd.uniform(-4, 4), shore - .25 - i * h * .024
        for f in range(FRAMES):
            key(o, f, location=(x + .4 * math.sin(TURN * f / FRAMES + i), 6, z))
    plate("Jetty", [(-5, -.05), (-1.7, -.05), (-1.7, -.2), (-5, -.2)], mat((8, 8, 24), 1), .01, loc=(0, 1, -h * .37))
    for x in (-3.6, -2.0):
        plate("Post", [(-.07, 0), (.07, 0), (.07, -1.4), (-.07, -1.4)], mat((8, 8, 24), 1), .01, loc=(x, 1, -h * .37))
    disc_shape("Head", .2, mat((8, 8, 24), 1), thick=.01, loc=(-2.5, .9, -h * .37 + .98))
    plate("Someone", [(-.22, 0), (.22, 0), (.16, .85), (-.16, .85)], mat((8, 8, 24), 1), .01, loc=(-2.5, .9, -h * .37 - .06))


def whale():
    """A whale on its way through the night clouds."""
    world((120, 130, 200), .55)
    light("SUN", (4, -8, 8), (0, 0, 0), 2.6, (255, 240, 220))
    h = view()
    disc_shape("Moon", 2.2 if TALL else 1.9, mat((255, 240, 200), 1), loc=(1.1, 9, h * .2))
    disc_shape("Crater", .4, mat((240, 218, 172), 1), thick=.01, loc=(1.9, 8.8, h * .27))
    disc_shape("Crater", .25, mat((240, 218, 172), 1), thick=.01, loc=(.4, 8.8, h * .3))
    rnd = random.Random(10)
    for i in range(30):
        o = ball("Star", rnd.choice((.04, .055, .075)), mat((255, 250, 226), 1), 1, loc=(rnd.uniform(-4.5, 4.5), 10, rnd.uniform(-h * .1, h * .55)))
        for f in range(FRAMES):
            key(o, f, scale=[1 if (f + i * 7) % 26 > 4 else .5] * 3)
    blue, deep, belly = mat((104, 164, 232), 0, .8), mat((60, 104, 196), 0, .8), mat((250, 250, 255), 0, .8)
    nose = [(0, .0), (.25, .5), (.9, .92), (1.8, 1.12), (2.7, 1.05), (3.6, .8), (4.4, .52), (5.1, .3), (5.6, .2)]
    bm_verts, n = [], 12
    swing = lambda s: .16 * max(0, s - 1.6) ** 1.35
    shapes = ([], [])
    for s, r in nose:
        for q in range(n):
            a = TURN * (q + .5) / n
            v = (2.6 - s, r * math.cos(a) * .9, r * math.sin(a) * (1 if math.sin(a) < 0 else .82))
            bm_verts.append(v)
            for shape, lag in zip(shapes, (math.sin(s * .45), -math.cos(s * .45))):
                shape.append((v[0], v[1], v[2] + swing(s) * lag))
    faces = [(j * n + q, j * n + (q + 1) % n, (j + 1) * n + (q + 1) % n, (j + 1) * n + q) for j in range(len(nose) - 1) for q in range(n)]
    body = empty("Whale")
    o = poly("Body", bm_verts, faces, [blue, deep, belly], parent=body)
    for p in o.data.polygons:
        front = p.center.x > -.7
        p.material_index = 2 if p.normal.z < -.25 and front else 1 if p.normal.z < .3 else 0
    o.shape_key_add(name="Still")
    keys = []
    for shape in shapes:
        k = o.shape_key_add(name="Swim")
        k.slider_min = -1
        for v, at in zip(k.data, shape):
            v.co = at
        keys.append(k)
    fluke = empty("Fluke", parent=body)
    for s in (-1, 1):
        poly("Fluke", [(.25, 0, 0), (-.2, s * .25, .04), (-1.35, s * 1.5, .1), (-.75, s * .2, 0)], [(0, 1, 2, 3)], blue if s < 0 else deep, parent=fluke)
    fins = []
    for s in (-1, 1):
        fin = empty("Fin", (1.0, s * .85, -.45), parent=body)
        poly("Fin", [(.45, 0, 0), (-.35, 0, 0), (-1.35, s * 1.25, -.25), (-.7, s * 1.35, -.3)], [(0, 1, 2, 3)], deep if s < 0 else blue, parent=fin)
        fins.append((s, fin))
    ball("Eye", .19, mat((20, 22, 40), 1), 1, parent=body, loc=(1.55, -.9, -.05))
    for f in range(FRAMES):
        a = TURN * f / 32
        for k, value in zip(keys, (math.cos(a), math.sin(a))):
            k.value = value
            k.keyframe_insert("value", frame=f)
        z = swing(5.6) * (math.cos(a) * math.sin(5.6 * .45) - math.sin(a) * math.cos(5.6 * .45))
        slope = -.75 * (math.cos(a) * math.cos(5.6 * .45) + math.sin(a) * math.sin(5.6 * .45)) * .9
        key(fluke, f, location=(-3.0, 0, z), rotation_euler=(.0, slope, 0))
        for s, fin in fins:
            key(fin, f, rotation_euler=(s * (.15 + .4 * math.sin(a + 1)), 0, 0))
        b = TURN * f / FRAMES
        key(body, f, location=(.25 + .3 * math.sin(b), 0, h * .04 + .35 * math.sin(b * 2)), rotation_euler=(-.1, -.12 - .1 * math.cos(b * 2), -.36), scale=[1.06 if TALL else 1.0] * 3)
    puff = [mat(c, 0, 1) for c in ((186, 178, 226), (222, 206, 236), (250, 232, 240))]
    for k, (z, y, size, speed) in enumerate(((-h * .26, 5, .9, 1), (-h * .38, 0, 1.1, 2), (-h * .5, -5, 1.3, 3))):
        bank = empty("Bank")
        span = 5.0
        lumps = [(i * span / 5 + rnd.uniform(-.2, .2), rnd.uniform(.55, 1) * size, rnd.uniform(-.3, .3)) for i in range(5)]
        for turn in range(-2, 5):
            for x, r, up in lumps:
                ball("Puff", r, puff[k], 2, smooth=False, parent=bank, loc=(x + turn * span, 0, up))
        for f in range(FRAMES):
            key(bank, f, location=(-span * speed * f / FRAMES, y, z))
    for x, z, y in ((-3.4, h * .4, 3), (3.4, h * .02, 4)):    # and a small one up there
        o = empty("Small cloud")
        for q, r in ((-.55, .35), (0, .5), (.55, .33)):
            ball("Puff", r, puff[1], 2, smooth=False, parent=o, loc=(q, 0, 0))
        for f in range(FRAMES):
            key(o, f, location=(x + 1.0 - 2.4 * f / FRAMES, y, z))


def soft_clock():
    """A watch that has had enough of the heat."""
    world((255, 236, 214), .75)
    light("SUN", (-9, -5, 7), (0, 0, 0), 2.6, (255, 226, 180))
    box("Desert", (200, 160, 1), mat((226, 170, 104), 0, 1), loc=(0, 60, -5.5))
    for x, tall, y in ((-13, 5, 60), (-6, 7.5, 66), (15, 6, 62), (22, 9, 70)):
        poly("Cliff", [(x - 6, y, -5), (x + 6, y, -5), (x + 3, y, tall - 5), (x - 2.5, y, tall - 4), (x, y - 4, -5)], [(0, 4, 3), (4, 2, 3), (4, 1, 2)], mat((190, 112, 86), 0, 1))
    wide = 3.0 if TALL else 4.3
    box("Ledge", (wide * 2, 5, 5), mat((116, 78, 88), 0, .9), loc=(0, 2.5, -2.5))
    face, rim, ink, blue = mat((130, 206, 226), 0, .5), mat((250, 196, 70), 0, .35), mat((30, 28, 54), 1), mat((224, 52, 60), 1)
    R, centre, soft = 2.35, (0, -.55), .5
    def place(x, y, z, m):
        """Where a spot on the watch ends up when it is m soft: over the edge and down, a bit longer each time."""
        past = -(y + centre[1] - .35)
        if past <= 0:
            return (x, y + centre[1], z)
        past *= 1 + .5 * m * (.55 + .45 * math.sin(x * 1.5 + .8))
        a = min(past / soft, math.pi / 2 * m)
        rest = past - a * soft
        return (x * (1 + .06 * m * min(1, past)), .35 - soft * math.sin(a) - rest * math.cos(a) - z * math.sin(a), z * math.cos(a) - soft * (1 - math.cos(a)) - rest * math.sin(a))
    nr, na = 12, 40
    levels = [0, .2, .4, .6, .8, 1]
    parts = []
    def sheet(name, r0, r1, z, m, count=na, rows=nr):
        spots = [((r0 + (r1 - r0) * i / rows) * math.cos(TURN * q / count), (r0 + (r1 - r0) * i / rows) * math.sin(TURN * q / count)) for i in range(rows + 1) for q in range(count)]
        faces = [(i * count + q, i * count + (q + 1) % count, (i + 1) * count + (q + 1) % count, (i + 1) * count + q) for i in range(rows) for q in range(count)]
        o = poly(name, [place(x, y, z, 0) for x, y in spots], faces, m)
        o.shape_key_add(name="0")
        for v in levels[1:]:
            k = o.shape_key_add(name=str(v))
            for d, (x, y) in zip(k.data, spots):
                d.co = place(x, y, z, v)
        parts.append(o)
    sheet("Rim", R * .8, R * 1.1, .10, rim, rows=5)
    sheet("Face", .001, R * .93, .16, face)
    marks = []
    for q in range(12):
        a = TURN * q / 12
        marks.append((ball("Hour", .27 if q % 3 == 0 else .15, ink, 1), R * .72 * math.cos(a), R * .72 * math.sin(a)))
    hands = []
    for long, thick, m, turns in ((1.5, .11, ink, 1), (1.0, .15, blue, .25)):
        c = bpy.data.curves.new("Hand", "CURVE")              # a line, so that it can melt with the rest
        c.dimensions, c.bevel_depth, c.bevel_resolution = "3D", thick, 1
        c.materials.append(m)
        line = c.splines.new("POLY")
        line.points.add(6)
        add("Hand", c)
        hands.append((line, long, turns))
    pin = ball("Pin", .2, rim, 2)
    drops = [ball("Drop", .2, face, 2) for _ in range(2)]
    for f in range(FRAMES):
        m = smooth(f / 46)
        m = .06 + .94 * m + (.03 * math.sin((f - 46) * .4) if f > 46 else 0)
        m = min(1, m)
        for o in parts:
            for k, v in zip(o.data.shape_keys.key_blocks[1:], levels[1:]):
                k.value = max(0, 1 - abs(m - v) / .2)
                k.keyframe_insert("value", frame=f)
        for o, x, y in marks:
            key(o, f, location=place(x, y, .2, m))
        for line, long, turns in hands:
            a = 1.9 - TURN * turns * f / FRAMES
            for q, point in enumerate(line.points):
                point.co = (*place(long * q / 6 * math.cos(a), long * q / 6 * math.sin(a), .3, m), 1)
                point.keyframe_insert("co", frame=f)
        key(pin, f, location=place(0, 0, .32, m))
        low = place(.0, -R * 1.08, .1, m)
        for q, o in enumerate(drops):
            t = (f - 30 - q * 11) % 22 / 22
            on = f >= 30 + q * 11
            key(o, f, location=(low[0] + (q - .5) * .7, low[1] - .05, low[2] - 5 * t * t), scale=[1 if on else .001] * 3)
    camera((2, -19, 6.4 if TALL else 5.8), (0, .2, .7 if TALL else .9), 27 if TALL else 37)


ANIMATIONS = {"blocks": blocks, "night-drive": night_drive, "orbit": orbit, "power-on": power_on, "strike": strike, "aero": aero,
              "turkey": turkey, "pipes": pipes, "dolphin": dolphin, "warp": warp,
              "silk": silk, "liquid": liquid, "ripple": ripple, "letters": letters, "mobile": mobile, "tiles": tiles, "crane": crane, "one-line": one_line,
              "hologram": hologram, "ink": ink, "kaleidoscope": kaleidoscope,
              "paper-sea": paper_sea, "starry": starry, "boogie": boogie, "op-art": op_art, "cut-outs": cut_outs, "koi": koi,
              "threads": threads, "bloom": bloom, "stairs": stairs,
              "fuji": fuji, "pop-art": pop_art, "zen": zen, "jellyfish": jellyfish, "golden-tree": golden_tree, "deco": deco, "circles": circles,
              "lanterns": lanterns, "whale": whale, "soft-clock": soft_clock}
PICTURES = {"handheld": handheld_picture, "sky-island": sky_island, "vacuum-tubes": vacuum_tubes, "dish-array": dish_array, "rover": rover,
            "table-radio": table_radio, "meadow": meadow, "aquarium": aquarium, "eco-city": eco_city, "arcade-cabinet": arcade_cabinet,
            "submarine": submarine, "lava-lamps": lava_lamps}


def build(name, radio):
    global S, TALL, NAME
    title = f"{name.replace('-', ' ').capitalize()} {radio}"
    old = bpy.data.scenes.get(title)
    if old:
        for o in list(old.collection.all_objects):
            bpy.data.objects.remove(o)
        bpy.data.scenes.remove(old)
        bpy.ops.outliner.orphans_purge(do_recursive=True)
    S = bpy.data.scenes.new(title)
    NAME, (w, h) = radio, RADIOS[radio]
    TALL = h > w
    moving = name in ANIMATIONS
    r = S.render
    r.engine = "BLENDER_EEVEE"
    size = OVER if not moving else OVER / 2                   # animations are half size: the radio doubles their pixels
    r.resolution_x, r.resolution_y, r.resolution_percentage = int(w * size), int(h * size), 100
    r.film_transparent = True
    r.image_settings.file_format, r.image_settings.color_mode = "PNG", "RGBA"
    S.view_settings.view_transform = "Standard"
    S.eevee.taa_render_samples = 16 if moving else 64
    S.frame_start, S.frame_end, r.fps, r.fps_base = 0, FRAMES - 1 if moving else 0, 50, 3   # 60 ms a frame
    (ANIMATIONS if moving else PICTURES)[name]()
    return S


def render(scene, folder, frames=None):
    os.makedirs(folder, exist_ok=True)
    bpy.context.window.scene = scene                          # only the scene in the window moves with frame_set
    for f in frames if frames is not None else range(scene.frame_start, scene.frame_end + 1):
        scene.frame_set(f)
        scene.render.filepath = os.path.join(folder, f"{f:03}.png")
        bpy.ops.render.render(write_still=True, scene=scene.name)
