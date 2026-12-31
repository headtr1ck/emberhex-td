"""The queen, a boss: the mother of them all, on four torn wings, her hind part hanging full of young.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/queen.py
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

chance = random.Random(41)
LINE = [Vector(p) for p in ((0, 0.200, 0.960), (0, 0.040, 0.930), (0, -0.200, 0.850), (0, -0.460, 0.760), (0, -0.680, 0.640), (0, -0.800, 0.500), (0, -0.830, 0.390))]
FAT = [0.090, 0.110, 0.215, 0.245, 0.190, 0.095, 0.050]


def along(s):
    """The middle of the hind part and how thick it is there, s from 0 to 1."""
    s = min(0.9999, max(0, s)) * (len(LINE) - 1)
    i = int(s)
    f = s - i
    return LINE[i].lerp(LINE[i + 1], f), FAT[i] + (FAT[i + 1] - FAT[i]) * (f * f * (3 - 2 * f))


EGGS = []
for k in range(64):
    s = 0.27 + 0.50 * ((k * 0.61803) % 1)
    a = k * 2.39996
    at, r = along(s)
    way = (along(s + 0.02)[0] - along(s - 0.02)[0]).normalized()
    up = Vector((1, 0, 0)).cross(way)
    d = Vector((1, 0, 0)) * math.sin(a) + up * math.cos(a)
    at = at + d * r * 0.80
    size = r * chance.uniform(0.34, 0.46)
    if all((at - q).length > 0.75 * (size + z) for q, z, _ in EGGS):
        EGGS.append((at, size, chance.uniform(0, 6.28)))
WINGS = [  # where it starts, where its front edge bends, its tip, and how deep it is
    [Vector((s * a[0], *a[1:])), Vector((s * b[0], *b[1:])), Vector((s * c[0], *c[1:])), deep]
    for s in (1, -1)
    for a, b, c, deep in (
        ((0.070, 0.190, 1.020), (0.480, 0.420, 1.120), (1.020, 0.330, 1.060), 0.400),
        ((0.070, 0.060, 1.000), (0.420, -0.060, 1.060), (0.780, -0.330, 1.000), 0.300),
    )
]
LEGS = [[Vector((s * x, y, z)) for x, y, z in points] for s in (1, -1) for points in (
    ((0.060, 0.260, 0.890), (0.200, 0.400, 0.860), (0.170, 0.500, 0.640)),
    ((0.070, 0.140, 0.880), (0.260, 0.160, 0.830), (0.230, 0.180, 0.580)),
)]


def build():
    lumps = []

    def put(part, stuff, bm):
        lumps.append((add(bm, stuff, smooth=True), part))

    # the hind part, swollen, with the young showing between her plates
    put("sack", "flesh", cable(LINE, [f * 0.88 for f in FAT], 40, 10))
    for at, r, _ in EGGS:
        put("sack", "flesh", lump(at, r))
    for n, s in enumerate((0.16, 0.26, 0.37, 0.48, 0.59, 0.70, 0.80)):
        at, r = along(s)
        way = along(s - 0.03)[0] - along(s + 0.03)[0]
        tip = math.degrees(math.atan2(way.z, way.y))
        put("sack", "shell", arch(at, r * 1.09, r * 1.13, 0.095 + 0.16 * r, tip, n + 2.5, 50 + 9 * math.sin(n * 2.1), 1.0, 0.030, 0.07))
        for a in (0.0, 0.55, -0.55):
            q = at + Vector((math.sin(a) * r * 1.10, 0, math.cos(a) * r * 1.14))
            put("sack", "horn", thorn(q, (math.sin(a), -0.7, math.cos(a)), (0.10 if a == 0 else 0.065) * chance.uniform(0.8, 1.3), 0.024 if a == 0 else 0.018, 0.4))
    at, r = along(0.97)
    for k in range(6):  # where they drop out
        a = 2 * math.pi * k / 6
        d = Vector((math.cos(a), math.sin(a), 0))
        put("sack", "shell", cable([at + d * 0.055 + Vector((0, 0, 0.070)), at + d * 0.075, at + d * 0.045 + Vector((0, 0, -0.080))], [0.022, 0.022, 0.006], 12, 6))
    put("sack", "flesh", lump(at + Vector((0, 0, -0.005)), (0.052, 0.052, 0.045)))

    # chest and head, and a crown that nobody could overlook
    put("chest", "flesh", cable([(0, 0.330, 0.960), (0, 0.220, 0.965), (0, 0.080, 0.950), (0, 0.000, 0.920)], [0.080, 0.135, 0.120, 0.085], 32, 10))
    for y, w, h, n in ((0.270, 0.142, 0.150, 1), (0.165, 0.150, 0.165, 2), (0.060, 0.128, 0.140, 3)):
        put("chest", "shell", arch((0, y, 0.950), w, h, 0.140, 0, n, 80, thick=0.028))
        put("chest", "horn", thorn((0, y - 0.03, 0.950 + h), (0, -0.5, 1), 0.130, 0.030, 0.3))
    put("head", "flesh", lump((0, 0.440, 0.935), (0.105, 0.130, 0.078)))
    put("head", "shell", lump((0, 0.440, 0.970), (0.116, 0.135, 0.062)))
    for k in range(7):
        a = (k - 3) * 0.42
        d = Vector((math.sin(a), 0, math.cos(a)))
        long = 0.250 - 0.030 * abs(k - 3) + 0.03 * (k % 2)
        foot = Vector((0, 0.365, 0.965)) + d * 0.070
        put("head", "horn", cable([foot, foot + d * long * 0.55 + Vector((0, -0.050, 0)), foot + d * long + Vector((0, -0.170, 0.020))], [0.032, 0.022, 0.006], 14, 8))
    for a, b in ((-1.0, -0.62), (-0.62, -0.20), (-0.20, 0.20), (0.20, 0.62), (0.62, 1.0)):  # skin between its spikes

        def shape(u, v, a=a, b=b):
            w = (a + b) / 2 + u * (b - a) / 2
            r = 0.070 + (0.150 - 0.035 * (1 - u * u)) * v
            return Vector((math.sin(w) * r, 0.365 - 0.10 * v * v, 0.965 + math.cos(w) * r))
        put("head", "flesh", grown(shape, 16, 12, 0.018))
    for s in (-1, 1):
        for x, y, z, r in ((0.066, 0.520, 1.000, 0.018), (0.096, 0.470, 0.995, 0.015), (0.045, 0.505, 0.945, 0.016), (0.080, 0.470, 0.925, 0.014)):
            put("head", "orange", lump((s * x, y, z), r))
        n = 0 if s > 0 else 1
        put(f"jaw_{n}", "horn", cable([(s * 0.060, 0.470, 0.895), (s * 0.165, 0.600, 0.880), (s * 0.130, 0.740, 0.875), (s * 0.018, 0.800, 0.865)], [0.040, 0.038, 0.027, 0.006], 16, 8))
        put(f"jaw_{n}", "horn", cable([(s * 0.112, 0.560, 0.865), (s * 0.060, 0.585, 0.855)], [0.018, 0.005], 10, 5))

    for n, (root, bend, tip, deep) in enumerate(WINGS):
        s = 1 if root.x > 0 else -1

        def edge(v, root=root, bend=bend, tip=tip):
            return root * (1 - v) ** 2 + (bend * 2 - (root + tip) / 2) * 2 * v * (1 - v) + tip * v * v

        def shape(u, v, edge=edge, deep=deep, n=n, s=s):
            k = (u + 1) / 2  # from the front edge backwards; v from root to tip
            p = edge(v)
            wide = deep * (0.35 + 0.65 * math.sin(math.pi * min(1, 0.12 + v * 0.80))) * (1 - 0.80 * smooth_step(0.75, 1.0, v))
            torn = 1 - 0.30 * abs(math.sin(v * 11 + n)) ** 0.7 * smooth_step(0.1, 0.3, v) - 0.12 * (0.5 + noise.noise(Vector((v * 14, n * 3.3, 0))))
            return p + Vector((-s * 0.12 * k * wide, -wide * torn * k, -0.05 * k * k + 0.018 * math.sin(v * 11 + n) * k))
        put(f"wing_{n}", "flesh", grown(shape, 40, 90, 0.017))
        put(f"wing_{n}", "shell", cable([edge(v) for v in (0, 0.25, 0.5, 0.75, 1.0)], [0.042, 0.032, 0.026, 0.017, 0.006], 14, 8))
        for q in range(4):  # ribs
            v = 0.14 + q * 0.23
            points = [Vector(shape(-1 + 2 * k, v + 0.10 * k * k)) + Vector((0, 0, 0.004)) for k in (0, 0.35, 0.7, 1.0)]
            put(f"wing_{n}", "shell", cable(points, [0.018, 0.014, 0.010, 0.006], 10, 6))
        put(f"wing_{n}", "horn", thorn(edge(0.52), (s * 0.4, 0.8, 0.5), 0.080, 0.020, 0.0))
    for i, points in enumerate(LEGS):
        limb(put, chance, i, *points, thick=0.032, bulge=0.9, spur=1.0, claw=0.4)
    return lumps


bones = {
    "chest": ((0, 0.080, 0.950), (0, 0.300, 0.950), None),
    "head": ((0, 0.340, 0.950), (0, 0.520, 0.930), "chest"),
    "jaw_0": ((0.060, 0.460, 0.895), (0.060, 0.680, 0.840), "head"),
    "jaw_1": ((-0.060, 0.460, 0.895), (-0.060, 0.680, 0.840), "head"),
}
CUTS = [0.12, 0.33, 0.52, 0.70, 0.86, 1.0]
SACK = []
for i, (a, b) in enumerate(zip(CUTS, CUTS[1:])):
    bones[f"sack_{i}"] = (tuple(along(a)[0]), tuple(along(b)[0]), f"sack_{i - 1}" if i else "chest")
    SACK.append(f"sack_{i}")
for n, (root, bend, tip, _) in enumerate(WINGS):
    bones[f"wing_{n}"] = (tuple(root), tuple(bend), "chest")
    bones[f"tip_{n}"] = (tuple(bend), tuple(tip), f"wing_{n}")
for i, (hip, knee, toe) in enumerate(LEGS):
    bones[f"thigh_{i}"] = (hip, knee, "chest")
    bones[f"shin_{i}"] = (knee, toe, f"thigh_{i}")


def weigh(part, p):
    if part.startswith("wing"):
        root, bend, tip, _ = WINGS[int(part[-1])]
        k = smooth_step(abs(bend.x) - 0.12, abs(bend.x) + 0.12, abs(p.x))
        return {part: 1 - k, f"tip_{part[-1]}": k}
    if part == "sack":
        out = {}
        for each in SACK:
            a, b = Vector(bones[each][0]), Vector(bones[each][1])
            t = min(1, max(0, (p - a).dot(b - a) / (b - a).length_squared))
            out[each] = 1 / (0.0004 + (p - a.lerp(b, t)).length_squared) ** 2
        total = sum(out.values())
        return {k: x / total for k, x in out.items()}
    return {part: 1.0}


def ember(part, stuff, p):
    if stuff != "flesh":
        return 0.0
    if part == "sack":
        if p.z < 0.42:
            return 1.3
        return young(p, EGGS, min((along(i / 30)[0] for i in range(31)), key=lambda q: (q - p).length))
    if part.startswith("wing"):
        # embers glow along the torn edge and in a net of vessels
        net = smooth_step(0.05, 0.0, abs(noise.noise(p * 7))) + 0.6 * smooth_step(0.06, 0.0, abs(noise.noise(p * 15 + Vector((3, 1, 2)))))
        return 0.03 + 0.22 * min(1, net) + 0.05 * max(0, noise.noise(p * 4))
    if part == "head":
        return 0.55 + 0.4 * noise.noise(p * 20)
    return 0.5 * max(0, 0.4 + noise.noise(p * 16))


def walk(t):
    """Two beats of the wings, fore and hind ones after each other, while the hind part swings below."""
    turn = 2 * math.pi
    beat = 2 * turn * t
    pose = {
        "chest": (turned((1, 0, 0), 0.05 * math.sin(beat - 0.8)) @ turned((0, 1, 0), 0.05 * math.sin(turn * t)), (0.02 * math.sin(turn * t), 0, -0.055 * math.sin(beat + 0.3))),
        "head": (turned((1, 0, 0), -0.06 * math.sin(beat - 0.8)) @ turned((0, 0, 1), 0.13 * math.sin(turn * t)), (0, 0, 0)),
    }
    for n, s in ((0, 1), (1, -1)):
        pose[f"jaw_{n}"] = (turned((0, 0, 1), -s * (0.10 + 0.18 * math.sin(turn * t + 1.0))), (0, 0, 0))
    for i, each in enumerate(SACK):
        pose[each] = (turned((1, 0, 0), 0.045 * math.sin(beat - 1.4 - 0.7 * i)) @ turned((0, 0, 1), 0.055 * math.sin(turn * t - 0.6 * i)), (0, 0, 0))
    for n in range(4):
        s = 1 if n < 2 else -1
        w = beat - (1.3 if n % 2 else 0)
        pose[f"wing_{n}"] = (turned((0, 1, 0), -s * (0.10 + 0.48 * math.sin(w))) @ turned((1, 0, 0), 0.20 * math.cos(w)), (0, 0, 0))
        pose[f"tip_{n}"] = (turned((0, 1, 0), -s * 0.38 * math.sin(w - 0.9)) @ turned((1, 0, 0), 0.15 * math.cos(w - 0.6)), (0, 0, 0))
    for i in range(4):
        w = turn * t + i * 1.4
        curl(bones, pose, f"thigh_{i}", f"shin_{i}", 0.10 * math.sin(w), 0.12 + 0.12 * math.sin(w - 0.8))
    return pose


def death(t):
    """The wings fold upwards, she drops like a stone, her hind part hits first and bursts flat."""
    fall = min(1.0, (max(0, t - 0.06) / 0.56) ** 2)
    hit = smooth_step(0.58, 0.88, t)
    cry = math.sin(math.pi * min(1, t / 0.6))
    bounce = 0.05 * math.sin(math.pi * min(1, max(0, (t - 0.62) / 0.2)))
    pose = {
        "chest": (turned((0, 0, 1), 0.35 * hit) @ turned((0, 1, 0), 0.30 * math.sin(math.pi * fall) + 0.30 * hit) @ turned((1, 0, 0), 0.50 * cry * (1 - hit) + 0.04 * hit), (0.05 * hit, 0.04 * hit, -0.800 * fall + 0.02 * hit + bounce)),
        "head": (turned((1, 0, 0), 0.5 * cry * (1 - hit) - 0.10 * hit) @ turned((0, 0, 1), 0.45 * hit), (0, 0, 0)),
        "jaw_0": (turned((0, 0, 1), -0.5 * cry - 0.3 * hit), (0, 0, 0)),
        "jaw_1": (turned((0, 0, 1), 0.5 * cry + 0.4 * hit), (0, 0, 0)),
    }
    flat = (0.12, 0.16, 0.22, 0.16, 0.04)  # it straightens out along the ground
    for i, each in enumerate(SACK):
        pose[each] = (turned((1, 0, 0), -(0.10 * cry * (1 - hit)) - flat[i] * 1.55 * hit) @ turned((0, 0, 1), 0.13 * hit * (i > 0)), (0, 0, 0.05 * hit if i == 0 else 0))
    for n in range(4):
        s = 1 if n < 2 else -1
        fold_ = (0.95 if n % 2 == 0 else 0.80) * cry * (1 - hit)
        rest = ((-0.16, -0.10), (-0.10, -0.12), (0.45, -0.95), (-0.06, -0.20))[n]
        flutter = 0.18 * math.sin(t * 45 + n) * (1 - hit) * cry
        pose[f"wing_{n}"] = (turned((0, 1, 0), -s * (fold_ + flutter + rest[0] * hit)) @ turned((0, 0, 1), s * (-0.30 if n % 2 == 0 else 0.10) * hit), (0, 0, 0))
        pose[f"tip_{n}"] = (turned((0, 1, 0), -s * (0.55 * fold_ - flutter + rest[1] * hit)), (0, 0, 0))
    for i in range(4):
        curl(bones, pose, f"thigh_{i}", f"shin_{i}", 0.25 * cry + (0.55 + 0.1 * i) * hit, 0.5 * cry * (1 - hit) + 0.9 * hit)
    return blend(walk(0), pose, smooth_step(0, 0.10, t))


make_creature("queen", build, bones, weigh, ember, walk, death, budget=10000, height=0.86, distance=4.0, walk_frames=28, death_frames=23, texture=1024, voxel=0.0070, uneven=1.4, tones={"horn": ((0.50, 0.37, 0.30), (0.24, 0.15, 0.13))}, veins={"shell": (10, 0.05, 0.57)})
