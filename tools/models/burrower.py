"""The burrower, a boss: an armoured worm that eats its way through rock with a ring of blades.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/burrower.py

It is built straight and laid into its curves by the animations.
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

chance = random.Random(21)
MOUTH = 0.70
BLADES = 6


def thick(y):
    """How thick the worm is at y."""
    back = (MOUTH - y) / 1.55
    return 0.158 * (0.92 + 0.08 * smooth_step(0, 0.18, back)) * (1 - 0.72 * smooth_step(0.50, 1.05, back))


def middle(y):
    return Vector((0, y, thick(y) * 0.98 + 0.006))


SHOVELS = [[Vector((s * x, y, z)) for x, y, z in ((0.110, 0.430, 0.130), (0.285, 0.440, 0.205), (0.400, 0.570, 0.010))] for s in (1, -1)]


def build():
    lumps = []

    def put(part, stuff, bm):
        lumps.append((add(bm, stuff, smooth=True), part))

    ys = [MOUTH - 0.06 - 1.44 * i / 14 for i in range(15)]
    put("worm", "flesh", cable([middle(y) for y in ys], [thick(y) * 0.90 for y in ys], 40, 6))
    # a ring of plate for every length of it, each lying over the next
    y, n = MOUTH - 0.075, 0
    while y > -0.78:
        r = thick(y)
        long = 0.075 + 0.62 * r * (1.12 if n % 2 else 0.95)
        put("worm", "shell", arch(middle(y - long * 0.3), r * 1.07, r * 1.07, long, 0, n + 1.5, 142, 0.7, 0.20 * r + 0.006, 0.20))
        top = middle(y - long * 0.55)
        for a, size in ((0.0, 1.0), (0.85, 0.75), (-0.85, 0.75)):
            way = Vector((math.sin(a), -0.65, math.cos(a)))
            put("worm", "horn", thorn(top + Vector((math.sin(a), 0, math.cos(a))) * r * 1.10, way, r * 0.55 * size * chance.uniform(0.75, 1.25), r * 0.15 * size, 0.45))
        y -= long * 1.0
        n += 1
    put("worm", "horn", cable([middle(-0.74), middle(-0.82) + Vector((0, 0, 0.012)), Vector((0, -0.93, 0.085))], [0.040, 0.028, 0.006], 14, 8))

    # the head: a collar, a burning gullet, and blades set round it that close to a drill
    c = middle(MOUTH)
    ring = [c + Vector((0.142 * math.cos(a), -0.050, 0.142 * math.sin(a))) for a in (2 * math.pi * i / 12 for i in range(13))]
    put("head", "shell", cable(ring, 0.040, 16, 6))
    put("head", "flesh", lump(c + Vector((0, -0.055, 0)), (0.125, 0.065, 0.125)))
    for k in range(12):  # teeth in the gullet
        a = 2 * math.pi * (k + 0.5) / 12
        d = Vector((math.cos(a), 0, math.sin(a)))
        put("head", "horn", cable([c + d * 0.113 + Vector((0, -0.020, 0)), c + d * 0.072 + Vector((0, 0.040, 0)), c + d * 0.042 + Vector((0, 0.045, 0))], [0.020, 0.014, 0.005], 10, 6))
    for k in range(BLADES):
        a = 2 * math.pi * (k + 0.5) / BLADES
        d, side = Vector((math.cos(a), 0, math.sin(a))), Vector((-math.sin(a), 0, math.cos(a)))

        def shape(u, v, d=d, side=side, k=k):
            w = 0.074 * math.sin(math.pi * min(1, 0.32 + 0.68 * v)) ** 0.8 * (1 - 0.15 * v)
            r = 0.155 + 0.066 * math.sin(math.pi * v * 0.85) - 0.060 * v * v - 0.030 * u * u
            return c + d * r + side * (u * w + 0.035 * v * v) + Vector((0, -0.055 + 0.270 * v, 0))
        put(f"blade_{k}", "shell", grown(shape, 24, 24, 0.036))
        ridge = [Vector(shape(0, v)) + d * 0.010 for v in (0.05, 0.4, 0.75, 1.0)]
        ridge.append(ridge[-1] + Vector((0, 0.055, 0)) - d * 0.030)
        put(f"blade_{k}", "horn", cable(ridge, [0.020, 0.026, 0.024, 0.016, 0.005], 14, 8))
        for v in (0.45, 0.7):
            for u in (-0.95, 0.95):
                p = Vector(shape(u, v))
                put(f"blade_{k}", "horn", cable([p, p - d * 0.042 + Vector((0, 0.018, 0))], [0.013, 0.004], 10, 5))
    for s in (-1, 1):  # small, useless eyes
        for x, z, r in ((0.125, 0.125, 0.017), (0.148, 0.092, 0.013), (0.098, 0.152, 0.012)):
            put("head", "orange", lump(c + Vector((s * x, -0.030, z)), r))

    # two shovels that throw the ground aside
    for n, (shoulder, elbow, tip) in enumerate(SHOVELS):
        s = 1 if n == 0 else -1
        put(f"arm_{n}", "flesh", lump(shoulder, (0.075, 0.085, 0.075)))
        put(f"arm_{n}", "shell", cable([shoulder, shoulder.lerp(elbow, 0.55) + Vector((0, 0, 0.030)), elbow], [0.062, 0.066, 0.046], 18, 8))
        put(f"arm_{n}", "horn", thorn(elbow, (s * 0.5, -0.4, 1), 0.080, 0.024, 0.4))

        def shape(u, v, s=s, elbow=elbow, tip=tip):
            q = elbow.lerp(tip, v)
            w = 0.055 + 0.100 * smooth_step(0, 0.7, v)
            return q + Vector((s * 0.75, -0.55, 0.10)) * (u * w) + Vector((0, 0, 0.040 * math.sin(math.pi * v) - 0.030 * u * u * v + 0.012))
        put(f"paw_{n}", "shell", grown(shape, 30, 20, 0.040))
        for u in (-0.9, -0.3, 0.3, 0.9):
            p = Vector(shape(u, 0.86))
            put(f"paw_{n}", "horn", cable([p, p + (tip - elbow) * 0.18 + Vector((0, 0, 0.012)), Vector((p.x, p.y, 0.012)) + Vector((s * 0.02, 0.110, 0))], [0.032, 0.029, 0.008], 12, 6))
    return lumps


bones = {"neck": ((0, 0.38, 0.2), (0, 0.58, 0.2), None), "head": ((0, 0.58, 0.2), (0, 0.72, 0.2), "neck")}
CUTS = [0.38, 0.24, 0.10, -0.04, -0.18, -0.32, -0.46, -0.60, -0.74, -0.90]
SPINE = []
for i, (a, b) in enumerate(zip(CUTS, CUTS[1:])):
    bones[f"spine_{i}"] = ((0, a, middle(a).z), (0, b, middle(b).z), f"spine_{i - 1}" if i else "neck")
    SPINE.append(f"spine_{i}")
for k in range(BLADES):
    a = 2 * math.pi * (k + 0.5) / BLADES
    q = middle(MOUTH) + Vector((math.cos(a) * 0.155, -0.055, math.sin(a) * 0.155))
    bones[f"blade_{k}"] = (tuple(q), tuple(q + Vector((0, 0.25, 0))), "head")
for n, (shoulder, elbow, tip) in enumerate(SHOVELS):
    bones[f"arm_{n}"] = (shoulder, elbow, "neck")
    bones[f"paw_{n}"] = (elbow, tip, f"arm_{n}")


def weigh(part, p):
    if part != "worm":
        return {part: 1.0}
    out, left = {}, 1.0
    for name, y in [("head", 0.58), ("neck", 0.38), *zip(SPINE, CUTS[1:-1])]:
        k = smooth_step(y - 0.05, y + 0.05, p.y) if left > 0 else 0
        out[name] = min(left, k)
        left -= out[name]
    out[SPINE[-1]] = max(0.0, left)
    return {k: x for k, x in out.items() if x > 0} or {SPINE[-1]: 1.0}


def ember(part, stuff, p):
    blotch = max(0, 0.45 + noise.noise(p * 12) + 0.4 * noise.noise(p * 33))
    if part == "head" and stuff == "flesh":
        c = middle(MOUTH)
        return 0.6 + 1.4 * smooth_step(0.11, 0.02, math.hypot(p.x, p.z - c.z))
    if part == "worm" and stuff == "flesh":
        return 0.45 + 0.85 * blotch
    if part.startswith("blade") and stuff == "shell":
        c = middle(MOUTH)  # lit from within
        return 0.8 * smooth_step(0.172, 0.138, math.hypot(p.x, p.z - c.z)) * (0.3 + blotch)
    return 0.0


STRIDE = 1.0  # as long as one bend of its body, so that it follows in its own track


def crawl(t, wide=0.165, rise=0.13, gape=0.0):
    turn = 2 * math.pi

    def way(p):
        k = 0.40 + 0.60 * smooth_step(0.6, 0.1, p.y)
        return Vector((wide * k * math.sin(turn * (p.y / STRIDE + t)), p.y, p.z + rise * smooth_step(0.18, 0.62, p.y) + 0.03 * max(0, math.sin(turn * (p.y / 0.6 + 2 * t))) * smooth_step(0.5, 0.2, p.y)))

    pose = {}
    # from the neck backwards, then forwards again to the head
    a, b = way(Vector(bones["neck"][0])), way(Vector(bones["neck"][1]))
    facing = Vector((0, 1, 0)).rotation_difference((b - a) * Vector((1, 1, 1)))
    pose["neck"] = (facing, a - Vector(bones["neck"][0]))
    above = placed(bones, pose, "neck")
    for each in SPINE:
        head, tail = Vector(bones[each][0]), Vector(bones[each][1])
        aim = (tail - head).rotation_difference(way(tail) - way(head))
        pose[each] = ((above.to_quaternion().inverted() @ aim).normalized(), (0, 0, 0))
        above = placed(bones, pose, each)
    look = turned((0, 0, 1), 0.10 * math.sin(turn * t + 2.2)) @ turned((1, 0, 0), -0.16 + 0.08 * math.sin(2 * turn * t))
    pose["head"] = ((facing.inverted() @ look).normalized(), (0, 0, 0))
    for k in range(BLADES):
        a = turn * (k + 0.5) / BLADES
        side = Vector((-math.sin(a), 0, math.cos(a)))
        wide_open = 0.24 + 0.30 * math.sin(2 * turn * t + 0.4) + gape
        pose[f"blade_{k}"] = (turned(side, -wide_open), (0, 0, 0))
    return pose


def dig(pose, t, moved=(0, 0, 0)):
    for n, (*_, tip) in enumerate(SHOVELS):  # two strokes in every cycle
        reach(bones, pose, f"arm_{n}", f"paw_{n}", tip, tread(2 * t + 0.5 * n, tip, STRIDE / 2, 0.16, 0.45) + Vector(moved))


def walk(t):
    pose = crawl(t)
    dig(pose, t)
    return pose


def death(t):
    """It rears, blades wide open, and falls on its side with a last ripple down its body."""
    rear = math.sin(math.pi * min(1, t / 0.62)) ** 1.0
    fall = smooth_step(0.34, 0.66, t)
    ripple = (1 - fall) + 0.6 * math.sin(math.pi * smooth_step(0.6, 1, t)) * (1 - t)
    pose = crawl(0.0, wide=0.165 + 0.02 * fall, rise=0.13 * (1 - fall) + 0.0, gape=0.45 * rear + 0.35 * fall - 0.10 * fall)
    turn, shift = pose["neck"]
    pose["neck"] = (turned((0, 1, 0), 0.95 * fall) @ turned((1, 0, 0), 0.62 * rear * (1 - 0.6 * fall)) @ turn, shift + Vector((0.10 * fall, 0, 0.10 * rear * (1 - fall) - 0.012 * fall)))
    turn, shift = pose["head"]
    pose["head"] = (turned((1, 0, 0), 0.35 * rear * (1 - fall)) @ turned((0, 0, 1), 0.45 * fall) @ turn, shift)
    # what follows it stays on the ground
    lift = placed(bones, pose, "neck").to_quaternion().inverted()
    first = crawl(0.0, wide=0.165 + 0.02 * fall, rise=0.0)
    world = placed(bones, first, SPINE[0]).to_quaternion()
    twist = turned((0, 1, 0), 0.75 * fall)
    drop = turned((1, 0, 0), 0.40 * rear * (1 - fall))
    pose[SPINE[0]] = ((lift @ twist @ drop @ world).normalized(), (0, 0, 0))
    for i, each in enumerate(SPINE[1:], 1):
        turn, _ = first[each]
        back = turned((1, 0, 0), -0.40 * rear * (1 - fall)) if i == 2 else Quaternion()
        pose[each] = (turned((0, 0, 1), (0.05 + 0.03 * i) * fall * (1 if i > 4 else -0.4)) @ turned((1, 0, 0), 0.10 * ripple * math.sin(t * 22 - i)) @ back @ turn, (0, 0, 0))
    for n, s in ((0, 1), (1, -1)):
        flail = 0.5 * math.sin(t * 24 + n * 2) * (1 - smooth_step(0.6, 0.95, t))
        pose[f"arm_{n}"] = (turned((0, 1, 0), -s * (0.9 * rear * (1 - fall) + 0.1 * flail - (0.25 if n == 0 else -0.35) * fall)), (0, 0, 0))
        pose[f"paw_{n}"] = (turned((1, 0, 0), 0.4 * flail - 0.3 * fall), (0, 0, 0))
    return blend(walk(0), pose, smooth_step(0, 0.12, t))


make_creature("burrower", build, bones, weigh, ember, walk, death, budget=9000, height=0.20, distance=3.3, walk_frames=48, death_frames=23, texture=1024, voxel=0.0070, uneven=1.2, veins={"shell": (9, 0.05, 0.60)}, tones={"horn": ((0.56, 0.42, 0.33), (0.28, 0.18, 0.15))})
