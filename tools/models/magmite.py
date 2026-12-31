"""The magmite: lava that has got up and walks on its fists, under slabs of its own cold crust.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/magmite.py
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

chance = random.Random(31)
LIMBS = [  # two arms and two short legs: joint, middle joint, where it stands
    [Vector((s * x, y, z)) for x, y, z in points]
    for s in (1, -1)
    for points in (
        ((0.165, 0.130, 0.300), (0.315, 0.170, 0.225), (0.290, 0.300, 0.060)),
        ((0.110, -0.190, 0.190), (0.205, -0.170, 0.165), (0.190, -0.260, 0.045)),
    )
]
CRATER = Vector((0, -0.020, 0.445))


def build():
    lumps = []

    def put(part, stuff, bm):
        lumps.append((add(bm, stuff, smooth=True), part))

    # the melt inside: heavy in the shoulders
    put("chest", "flesh", lump((0, 0.080, 0.270), (0.200, 0.170, 0.150), detail=(32, 24)))
    put("hips", "flesh", lump((0, -0.140, 0.205), (0.140, 0.160, 0.115), detail=(32, 24)))
    put("chest", "flesh", lump(CRATER + Vector((0, 0, -0.060)), (0.095, 0.095, 0.055)))
    # slabs of crust, with gaps where it shines through
    k = 0
    for part, x, y, z, sx, sy, sz, turn in (
        ("chest", 0.185, 0.090, 0.365, 0.120, 0.120, 0.095, 0.3), ("chest", -0.190, 0.080, 0.355, 0.115, 0.130, 0.100, -0.5),
        ("chest", 0.000, 0.190, 0.350, 0.090, 0.075, 0.080, 0.1), ("chest", 0.120, -0.075, 0.375, 0.080, 0.080, 0.075, 0.9),
        ("chest", -0.115, -0.085, 0.370, 0.082, 0.078, 0.080, -0.2), ("chest", 0.090, 0.205, 0.235, 0.080, 0.060, 0.075, 0.6),
        ("chest", -0.095, 0.205, 0.230, 0.078, 0.062, 0.075, -0.7), ("chest", 0.015, -0.125, 0.345, 0.065, 0.060, 0.070, 0.2),
        ("hips", 0.095, -0.200, 0.255, 0.085, 0.090, 0.070, 0.4), ("hips", -0.090, -0.205, 0.250, 0.090, 0.085, 0.068, -0.3),
        ("hips", 0.005, -0.285, 0.200, 0.080, 0.060, 0.070, 0.1), ("hips", 0.140, -0.110, 0.200, 0.055, 0.080, 0.060, 0.0), ("hips", -0.140, -0.110, 0.200, 0.055, 0.080, 0.060, 0.2),
    ):
        k += 1
        put(part, "rock", boulder((x, y, z), (sx, sy, sz), k, 14, turn))
    # columns that have grown round the vent in its back, as basalt does
    for n in range(9):
        a = 2 * math.pi * n / 9 + chance.uniform(-0.1, 0.1)
        d = Vector((math.cos(a), math.sin(a), 0))
        foot = CRATER + d * 0.105 + Vector((0, 0, -0.100))
        tip = foot + d * 0.045 + Vector((0, -0.020, 0.115 + chance.uniform(-0.02, 0.055)))
        way = (tip - foot)
        bm = rings([(0, 0.044), (way.length * 0.93, 0.036), (way.length, 0.026)], 6, a)
        bm.transform(Matrix.Translation(foot) @ way.to_track_quat("Z", "Y").to_matrix().to_4x4())
        put("chest", "rock", bm)
    # hardly a head: a slab with a glowing slit under it
    put("head", "flesh", lump((0, 0.315, 0.262), (0.070, 0.075, 0.045)))
    put("head", "rock", boulder((0, 0.310, 0.322), (0.098, 0.098, 0.040), 40, 12))
    put("head", "rock", boulder((0, 0.345, 0.205), (0.092, 0.092, 0.036), 41, 12))
    for k in range(5):  # broken teeth, above and below
        x = (k - 2) * 0.034
        y = 0.402 - 9.0 * x * x
        put("head", "rock", boulder((x, y, 0.287 - 0.006 * (k % 2)), (0.017, 0.016, 0.030), 90 + k, 8))
        put("head", "rock", boulder((x + 0.016, y - 0.004, 0.238), (0.016, 0.016, 0.024), 95 + k, 8))
    for s in (-1, 1):  # eyes on top, and tusks of basalt
        put("head", "orange", lump((s * 0.050, 0.392, 0.328), (0.034, 0.012, 0.011), -s * 0.75))
        put("head", "rock", boulder((s * 0.050, 0.365, 0.352), (0.050, 0.034, 0.022), 44 + s, 10, -s * 0.6))
        bm = rings([(0, 0.027), (0.075, 0.018), (0.115, 0.006)], 6)
        bm.transform(Matrix.Translation((s * 0.078, 0.390, 0.215)) @ Vector((s * 0.35, 0.75, 0.65)).to_track_quat("Z", "Y").to_matrix().to_4x4())
        put("head", "rock", bm)
    for i, (hip, knee, foot) in enumerate(LIMBS):
        arm = i % 2 == 0
        thick = 0.066 if arm else 0.055
        put(f"thigh_{i}", "flesh", cable([hip, hip.lerp(knee, 0.5), knee], [thick, thick * 0.85, thick * 0.8], 18, 8))
        put(f"shin_{i}", "flesh", cable([knee, knee.lerp(foot, 0.5), foot], [thick * 0.8, thick * 0.85, thick], 18, 8))
        put(f"thigh_{i}", "rock", boulder(hip.lerp(knee, 0.55) + Vector((0, 0, 0.022)), (thick * 1.25, thick * 1.2, thick * 0.95), 50 + i, 12, i))
        put(f"shin_{i}", "rock", boulder(knee.lerp(foot, 0.35) + Vector((0.01 if hip.x > 0 else -0.01, -0.012, 0.0)), (thick * 1.15, thick * 1.15, thick * 1.1), 60 + i, 12, i))
        if arm:  # fists as large as its head
            put(f"shin_{i}", "rock", boulder(foot + Vector((0, 0.010, 0.022)), (0.098, 0.105, 0.080), 70 + i, 14, 0.4 * i))
            for q in (-1, 0, 1):
                put(f"shin_{i}", "rock", boulder(foot + Vector((q * 0.058, 0.090, 0.000)), (0.036, 0.046, 0.044), 80 + i * 4 + q, 10))
        else:
            put(f"shin_{i}", "rock", boulder(foot + Vector((0, 0.018, 0.005)), (0.072, 0.092, 0.050), 70 + i, 14, 0.3))
    return lumps


bones = {
    "hips": ((0, -0.080, 0.210), (0, -0.300, 0.210), "chest"),
    "chest": ((0, -0.060, 0.250), (0, 0.200, 0.280), None),
    "head": ((0, 0.230, 0.270), (0, 0.420, 0.260), "chest"),
}
bones = {k: bones[k] for k in ("chest", "hips", "head")}
for i, (hip, knee, foot) in enumerate(LIMBS):
    bones[f"thigh_{i}"] = (hip, knee, "chest" if i % 2 == 0 else "hips")
    bones[f"shin_{i}"] = (knee, foot, f"thigh_{i}")


def weigh(part, p):
    return {part: 1.0}


def ember(part, stuff, p):
    if stuff != "flesh":
        return 0.0
    swirl = 0.5 + noise.noise(p * 14 + 0.6 * noise.noise_vector(p * 9)) + 0.4 * noise.noise(p * 40)
    vent = smooth_step(0.10, 0.02, math.hypot(p.x - CRATER.x, p.y - CRATER.y)) * smooth_step(0.33, 0.38, p.z)
    if part == "head":
        return 0.45 + 0.9 * max(0, swirl)
    return (0.15 + 0.8 * max(0, swirl)) * (0.55 if part == "hips" or part[:4] in ("thig", "shin") else 1) + 1.2 * vent


STRIDE = 0.40


def walk(t):
    """It throws its weight from fist to fist and drags its hind part after."""
    turn = 2 * math.pi
    pose = {
        "chest": (turned((0, 1, 0), 0.10 * math.sin(turn * t)) @ turned((0, 0, 1), 0.10 * math.cos(turn * t)) @ turned((1, 0, 0), 0.04 * math.sin(2 * turn * t)), (0.018 * math.sin(turn * t), 0, 0.016 * math.sin(2 * turn * t + 0.9))),
        "hips": (turned((0, 0, 1), -0.16 * math.cos(turn * t - 0.3)) @ turned((0, 1, 0), -0.13 * math.sin(turn * t)), (0, 0, 0)),
        "head": (turned((0, 0, 1), -0.12 * math.cos(turn * t)) @ turned((1, 0, 0), 0.10 * math.sin(2 * turn * t - 0.6)), (0, 0, 0)),
    }
    for i, (*_, foot) in enumerate(LIMBS):
        at = t + {0: 0.0, 1: 0.55, 2: 0.5, 3: 0.05}[i]
        reach(bones, pose, f"thigh_{i}", f"shin_{i}", foot, tread(at, foot, STRIDE, 0.10 if i % 2 == 0 else 0.05, 0.62))
    return pose


def death(t):
    """It goes stiff, cracks, and falls into a heap of its own stones."""
    rear = math.sin(math.pi * min(1, t / 0.50))
    down = smooth_step(0.30, 0.66, t)
    thud = 0.035 * math.sin(math.pi * min(1, max(0, (t - 0.66) / 0.18)))
    pose = {
        "chest": (turned((1, 0, 0), 0.40 * rear * (1 - down) - 0.10 * down) @ turned((0, 1, 0), 0.16 * down), (0, -0.02 * rear + 0.03 * down, 0.05 * rear * (1 - down) - 0.165 * down + thud), (1 + 0.12 * down, 1 + 0.10 * down, 1 - 0.22 * down)),
        "hips": (turned((1, 0, 0), -0.25 * rear * (1 - down) + 0.08 * down) @ turned((0, 0, 1), 0.35 * down), (0, 0, 0.010 * down)),
        "head": (turned((1, 0, 0), 0.40 * rear * (1 - down) - 0.55 * down) @ turned((0, 0, 1), -0.4 * down), (0, 0.02 * down, -0.02 * down)),
    }
    for i, (*_, foot) in enumerate(LIMBS):
        s = 1 if foot.x > 0 else -1
        out = Vector((s * 0.10, 0.09 if i == 0 else (0.0 if i == 2 else -0.06), 0)) * down
        lift = Vector((0, 0.02, 0.20)) * rear * (1 - down) if i % 2 == 0 else Vector()
        reach(bones, pose, f"thigh_{i}", f"shin_{i}", foot, foot + out + lift)
    return blend(walk(0), pose, smooth_step(0, 0.12, t))


make_creature("magmite", build, bones, weigh, ember, walk, death, budget=2800, height=0.20, distance=1.9, walk_frames=30, death_frames=22, voxel=0.0045, uneven=0.7, veins={"rock": (6.0, 0.055, 0.40)})
