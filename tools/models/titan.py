"""The titan, the last boss: a walking mountain on four pillars, with a furnace for a mouth.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/titan.py
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

chance = random.Random(43)
OUT = Vector((0, 0.150, 0.060))
LEGS = [  # hip, knee, ankle, how thick
    ([Vector((s * x, y, z)) for x, y, z in points], thick)
    for s in (1, -1)
    for points, thick in (
        (((0.290, 0.360, 1.020), (0.530, 0.480, 0.640), (0.540, 0.600, 0.130)), 0.150),
        (((0.230, -0.480, 0.900), (0.440, -0.500, 0.580), (0.440, -0.640, 0.130)), 0.128),
    )
]


def build():
    lumps = []

    def put(part, stuff, bm):
        lumps.append((add(bm, stuff, smooth=True), part))

    def ball(at, size):
        return lump(at, size, detail=(40, 28))

    # the trunk: a hump of shoulders that falls off behind
    put("chest", "flesh", ball((0, 0.280, 1.030), (0.350, 0.370, 0.310)))
    put("chest", "flesh", ball((0, 0.000, 0.980), (0.290, 0.330, 0.250)))
    put("hips", "flesh", ball((0, -0.420, 0.900), (0.250, 0.320, 0.220)))
    put("chest", "flesh", ball((0, 0.300, 0.840), (0.220, 0.280, 0.170)))
    # plates over it, each the size of an ordinary creature
    for part, y, z, w, h, l, tip, n, span in (
        ("chest", 0.480, 0.980, 0.345, 0.350, 0.260, 14, 1, 80), ("chest", 0.290, 1.000, 0.395, 0.385, 0.270, 4, 2, 86),
        ("chest", 0.080, 0.980, 0.365, 0.345, 0.260, -6, 3, 82), ("chest", -0.120, 0.945, 0.315, 0.300, 0.240, -10, 4, 80),
        ("hips", -0.310, 0.900, 0.290, 0.270, 0.240, -10, 5, 82), ("hips", -0.500, 0.865, 0.265, 0.250, 0.240, -14, 6, 84), ("hips", -0.670, 0.820, 0.200, 0.200, 0.220, -22, 7, 84),
    ):
        put(part, "shell", arch((0, y, z), w, h, l, tip, n + 0.3, span, 1.0, 0.060, 0.06))
    # broken towers of shell along the back, two rows and a middle one, like a mountain range
    for part, x, y, z, long, thick in (
        ("chest", 0.000, 0.400, 1.340, 0.300, 0.080), ("chest", 0.170, 0.300, 1.330, 0.360, 0.090), ("chest", -0.180, 0.260, 1.320, 0.400, 0.095),
        ("chest", 0.030, 0.130, 1.310, 0.420, 0.095), ("chest", 0.190, 0.040, 1.230, 0.320, 0.080), ("chest", -0.170, -0.020, 1.220, 0.290, 0.078),
        ("chest", 0.010, -0.120, 1.220, 0.330, 0.080), ("hips", 0.120, -0.270, 1.120, 0.230, 0.065), ("hips", -0.120, -0.330, 1.110, 0.250, 0.066),
        ("hips", 0.010, -0.450, 1.090, 0.240, 0.066), ("hips", 0.000, -0.640, 0.990, 0.170, 0.052),
    ):
        way = Vector((x * 1.8 + chance.uniform(-0.1, 0.1), -0.45, 1)).normalized()
        at = Vector((x, y, z)) - way * 0.10
        put(part, "shell", cable([at, at + way * long * 0.5, at + way * long + Vector((0, -long * 0.18, 0))], [thick * 1.15, thick * 0.78, thick * 0.22], 7, 8))
        put(part, "horn", cable([at + way * long * 0.72 + Vector((0, -long * 0.04, 0)), at + way * long * 1.14 + Vector((0, -long * 0.24, 0))], [thick * 0.42, 0.006], 8, 6))

    # the head hangs low between the shoulders: a skull like an anvil, tusks, and fire in its throat
    put("head", "flesh", ball((0, 0.700, 0.850), (0.170, 0.200, 0.130)))
    put("head", "shell", ball((0, 0.730, 0.930), (0.200, 0.215, 0.095)))
    put("head", "shell", cable([(0, 0.560, 1.030), (0, 0.760, 1.035), (0, 0.930, 0.930)], [0.070, 0.085, 0.040], 20, 8))
    put("jaw", "shell", ball((0, 0.750, 0.725), (0.145, 0.190, 0.050)))
    put("jaw", "flesh", ball((0, 0.740, 0.760), (0.115, 0.160, 0.035)))
    for s in (-1, 1):
        put("head", "horn", cable([(s * 0.150, 0.650, 0.960), (s * 0.330, 0.700, 1.010), (s * 0.400, 0.880, 1.000), (s * 0.330, 1.050, 0.950)], [0.070, 0.062, 0.042, 0.008], 18, 10))
        put("head", "shell", cable([(s * 0.070, 0.600, 0.990), (s * 0.130, 0.760, 0.985), (s * 0.100, 0.910, 0.920)], [0.050, 0.055, 0.025], 16, 8))
        for x, y, z, r in ((0.110, 0.850, 0.985, 0.036), (0.155, 0.800, 0.965, 0.026), (0.090, 0.915, 0.895, 0.018), (0.165, 0.790, 0.915, 0.016)):
            put("head", "orange", lump((s * x, y, z), r))
        put("jaw", "horn", cable([(s * 0.110, 0.860, 0.720), (s * 0.150, 0.960, 0.750), (s * 0.120, 0.990, 0.860)], [0.040, 0.034, 0.007], 14, 8))
        for k in range(4):
            x, y = 0.045 + 0.030 * k, 0.915 - 0.030 * k * k * 0.5
            put("head", "horn", cable([(s * x, y, 0.850), (s * x, y + 0.012, 0.775)], [0.018, 0.005], 10, 5))
            put("jaw", "horn", cable([(s * (x - 0.012), y - 0.010, 0.745), (s * (x - 0.012), y, 0.810)], [0.016, 0.005], 10, 5))
    # the tail, a club
    tail = [Vector(p) for p in ((0, -0.680, 0.840), (0, -0.850, 0.760), (0, -1.000, 0.640), (0, -1.110, 0.540))]
    put("tail", "shell", cable(tail, [0.150, 0.095, 0.070, 0.085], 20, 10))
    for k in range(5):
        a = 2 * math.pi * k / 5
        put("tail", "horn", thorn(tail[3] + Vector((math.cos(a) * 0.050, 0, math.sin(a) * 0.050)), (math.cos(a), -0.6, math.sin(a)), 0.110, 0.032, 0.2))

    for i, ((hip, knee, ankle), r) in enumerate(LEGS):
        s = 1 if hip.x > 0 else -1
        out = Vector((s, 0, 0))
        put(f"thigh_{i}", "flesh", cable([hip, hip.lerp(knee, 0.5), knee], [r * 1.25, r * 1.05, r * 0.78], 26, 10))
        put(f"thigh_{i}", "shell", cable([hip + out * 0.03 + Vector((0, 0, 0.06)), hip.lerp(knee, 0.45) + out * r * 0.45, knee + out * r * 0.12], [r * 0.95, r * 0.95, r * 0.66], 24, 10))
        put(f"thigh_{i}", "horn", cable([knee + out * r * 0.3, knee + out * r * 1.1 + Vector((0, 0, r * 0.5)), knee + out * r * 1.5 + Vector((0, 0, r * 1.5))], [r * 0.50, r * 0.34, r * 0.05], 14, 8))
        put(f"shin_{i}", "flesh", cable([knee, knee.lerp(ankle, 0.5), ankle], [r * 0.80, r * 0.72, r * 0.80], 24, 10))
        for q in range(3):  # rings of plate down to the foot
            at = knee.lerp(ankle, 0.12 + 0.30 * q)
            down = knee.lerp(ankle, 0.38 + 0.30 * q)
            put(f"shin_{i}", "shell", cable([at, at.lerp(down, 0.7), down], [r * 0.74, r * 0.92, r * 1.02], 22, 6))
        put(f"foot_{i}", "shell", dome((r * 1.32, r * 1.42, 0.190), (ankle.x, ankle.y + 0.02, 0.022), 0.0))
        for q in range(5):
            a = -1.15 + q * 0.575
            d = Vector((math.sin(a), math.cos(a), 0))
            foot = Vector((ankle.x, ankle.y + 0.02, 0.060)) + d * r * 1.18
            put(f"foot_{i}", "horn", cable([foot, foot + d * 0.060 + Vector((0, 0, -0.012)), foot + d * 0.115 + Vector((0, 0, -0.050))], [0.044, 0.036, 0.008], 12, 6))
    # (the head was modelled close to the chest; it hangs further out)
    for o, part in lumps:
        if part in ("head", "jaw"):
            o.data.transform(Matrix.Translation(OUT))
    put("chest", "flesh", cable([(0, 0.450, 0.980), (0, 0.620, 0.960), (0, 0.760, 0.950)], [0.200, 0.165, 0.130], 28, 8))
    put("chest", "shell", arch((0, 0.655, 0.955), 0.190, 0.185, 0.130, 12, 9.3, 70, 1.0, 0.045, 0.06))
    return lumps


bones = {
    "chest": ((0, -0.150, 0.950), (0, 0.300, 1.000), None),
    "hips": ((0, -0.200, 0.920), (0, -0.650, 0.880), "chest"),
    "head": ((0, 0.640, 0.970), (0, 1.050, 0.940), "chest"),
    "jaw": ((0, 0.750, 0.840), (0, 1.070, 0.790), "head"),
    "tail_0": ((0, -0.680, 0.840), (0, -0.900, 0.725), "hips"),
    "tail_1": ((0, -0.900, 0.725), (0, -1.110, 0.540), "tail_0"),
}
for i, ((hip, knee, ankle), _) in enumerate(LEGS):
    bones[f"thigh_{i}"] = (hip, knee, "chest" if i % 2 == 0 else "hips")
    bones[f"shin_{i}"] = (knee, ankle, f"thigh_{i}")
    bones[f"foot_{i}"] = (ankle, ankle + Vector((0, 0.150, -0.080)), f"shin_{i}")


def weigh(part, p):
    if part == "tail":
        k = smooth_step(-0.82, -0.98, p.y)
        return {"tail_0": 1 - k, "tail_1": k}
    if part in ("chest", "hips"):
        k = smooth_step(-0.10, -0.32, p.y)
        return {"chest": 1 - k, "hips": k}
    return {part: 1.0}


def ember(part, stuff, p):
    if stuff != "flesh":
        return 0.0
    blotch = max(0, 0.42 + noise.noise(p * 8) + 0.5 * noise.noise(p * 22))
    if part in ("head", "jaw"):
        return 1.0 + 1.0 * smooth_step(0.93, 0.83, p.y)
    if part in ("chest", "hips"):
        return 0.10 + 0.95 * blotch
    return 0.75 * blotch * smooth_step(0.3, 0.6, p.z)


STRIDE = 0.72


def walk(t):
    """One foot at a time; at every step the whole mountain sinks into the leg that stands."""
    turn = 2 * math.pi
    pose = {
        "chest": (turned((0, 1, 0), 0.050 * math.sin(turn * t)) @ turned((0, 0, 1), 0.045 * math.cos(turn * t)) @ turned((1, 0, 0), 0.022 * math.sin(2 * turn * t)), (0.035 * math.sin(turn * t), 0, -0.020 + 0.026 * math.sin(2 * turn * t + 0.8))),
        "hips": (turned((0, 0, 1), -0.080 * math.cos(turn * t - 0.4)) @ turned((0, 1, 0), -0.080 * math.sin(turn * t - 0.6)), (0, 0, 0)),
        "head": (turned((0, 0, 1), 0.13 * math.sin(turn * t - 0.8)) @ turned((1, 0, 0), 0.075 * math.sin(2 * turn * t - 0.6)), (0, 0, 0)),
        "jaw": (turned((1, 0, 0), -0.10 - 0.10 * math.sin(turn * t)), (0, 0, 0)),
        "tail_0": (turned((0, 0, 1), 0.20 * math.sin(turn * t - 1.0)), (0, 0, 0)),
        "tail_1": (turned((0, 0, 1), 0.28 * math.sin(turn * t - 1.9)) @ turned((1, 0, 0), 0.10 * math.sin(2 * turn * t - 1)), (0, 0, 0)),
    }
    for i, ((*_, ankle), _) in enumerate(LEGS):
        at = t + {0: 0.0, 1: 0.27, 2: 0.5, 3: 0.77}[i]
        reach(bones, pose, f"thigh_{i}", f"shin_{i}", ankle, tread(at, ankle, STRIDE, 0.17, 0.68), foot=f"foot_{i}")
    return pose


def death(t):
    """It roars, its front legs break, it goes down on its chest and rolls onto its side."""
    roar = math.sin(math.pi * min(1, t / 0.46))
    knees = smooth_step(0.22, 0.60, t)
    side = smooth_step(0.48, 0.86, t)
    thud = 0.04 * math.sin(math.pi * min(1, max(0, (t - 0.60) / 0.16))) + 0.02 * math.sin(math.pi * min(1, max(0, (t - 0.84) / 0.13)))
    pose = {
        "chest": (turned((0, 1, 0), 0.62 * side) @ turned((1, 0, 0), 0.20 * roar * (1 - knees) - 0.24 * knees * (1 - side) - 0.05 * side), (0.10 * side, 0.05 * knees, 0.03 * roar * (1 - knees) - 0.42 * knees - 0.16 * side + thud)),
        "hips": (turned((1, 0, 0), 0.05 * knees) @ turned((0, 1, 0), 0.16 * side) @ turned((0, 0, 1), 0.18 * side), (0, 0, 0)),
        "head": (turned((1, 0, 0), 0.55 * roar * (1 - knees) - 0.10 * side) @ turned((0, 0, 1), -0.30 * side), (0, 0, 0)),
        "jaw": (turned((1, 0, 0), -0.55 * roar - 0.30 * side), (0, 0, 0)),
        "tail_0": (turned((1, 0, 0), 0.35 * roar - 0.05 * side) @ turned((0, 0, 1), 0.3 * side), (0, 0, 0)),
        "tail_1": (turned((1, 0, 0), 0.40 * roar + 0.30 * side) @ turned((0, 0, 1), 0.35 * side), (0, 0, 0)),
    }
    for i, ((*_, ankle), _) in enumerate(LEGS):
        s = 1 if ankle.x > 0 else -1
        # those on the side it falls to are pushed out, the others lift off the ground
        front = i % 2 == 0
        out = Vector((s * (0.24 if front else 0.18), 0.16 if front else -0.20, 0)) * knees
        if s < 0:
            out += Vector((-0.12, 0, 0.20 if front else 0.13)) * side
        reach(bones, pose, f"thigh_{i}", f"shin_{i}", ankle, ankle + out, foot=f"foot_{i}")
        turn, shift = pose[f"foot_{i}"]
        pose[f"foot_{i}"] = (turn.slerp(Quaternion(), 0.6 * side if s < 0 else 0.0), shift)
    return blend(walk(0), pose, smooth_step(0, 0.10, t))


make_creature("titan", build, bones, weigh, ember, walk, death, budget=11000, height=0.75, distance=4.6, walk_frames=60, death_frames=23, texture=1024, voxel=0.0085, uneven=1.8, veins={"shell": (8, 0.05, 0.58)})
