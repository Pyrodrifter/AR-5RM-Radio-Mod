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


ANIMATIONS = {"blocks": blocks, "night-drive": night_drive, "orbit": orbit, "power-on": power_on, "strike": strike, "aero": aero,
              "turkey": turkey, "pipes": pipes, "dolphin": dolphin, "warp": warp}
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
