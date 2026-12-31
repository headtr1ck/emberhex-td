"""The shellback: a walking dome of thick plates, with little more than its feet showing.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/shellback.py
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

chance = random.Random(7)
WIDE, LONG, HIGH, MIDDLE = 0.345, 0.420, 0.345, -0.02
LEGS = [
    [Vector((s * x, y, z)) for x, y, z in points]
    for s in (1, -1)
    for points in (
        ((0.130, 0.235, 0.130), (0.245, 0.300, 0.150), (0.300, 0.350, 0.012)),
        ((0.165, 0.000, 0.130), (0.310, 0.000, 0.150), (0.385, 0.000, 0.012)),
        ((0.130, -0.240, 0.130), (0.240, -0.310, 0.150), (0.290, -0.370, 0.012)),
    )
]


def build():
    lumps = []

    def put(part, stuff, bm):
        lumps.append((add(bm, stuff, smooth=True), part))

    put("body", "flesh", dome((WIDE * 0.86, LONG * 0.92, HIGH * 0.80), (0, MIDDLE, 0.110)))
    put("body", "flesh", lump((0, MIDDLE, 0.115), (WIDE * 0.80, LONG * 0.86, 0.075), detail=(48, 32)))
    for n in range(6):  # its belly is jointed too, which shows when it lies on its back
        y = MIDDLE + LONG * (0.62 - 0.25 * n)
        w = WIDE * 0.80 * math.sqrt(max(0.1, 1 - ((y - MIDDLE) / (LONG * 0.95)) ** 2))
        put("body", "shell", cable([(-w, y, 0.075), (-w * 0.5, y - 0.018, 0.048), (0, y - 0.026, 0.042), (w * 0.5, y - 0.018, 0.048), (w, y, 0.075)], [0.030, 0.042, 0.046, 0.042, 0.030], 14, 8))
    # bands of armour one behind the other, each lying over the next like roof tiles
    edges = [0.88, 0.56, 0.20, -0.17, -0.53, -0.92]
    for n, (a, b) in enumerate(zip(edges, edges[1:])):
        def shape(u, v, a=a, b=b, n=n):
            k = a + (b - a) * v * 1.04
            r = math.sqrt(max(0.0, 1 - k * k))
            angle = u * math.radians(97)
            p = Vector((u * 2.6, v * 1.1, n * 4.3))
            r *= 0.90 + 0.125 * smooth_step(0, 0.75, v) + 0.035 * noise.noise(p * 1.6)
            # three keels run along the back
            r *= 1 + (0.03 + 0.07 * v) * (fold(angle, 0.16) + 0.7 * fold(abs(angle) - 0.72, 0.14))
            back = 0.040 * v * v * (noise.noise(p * 2.6) + 0.9 * fold(angle, 0.22) + 0.6 * fold(abs(angle) - 0.72, 0.18))
            flat = 1.0 - 0.10 * smooth_step(0.7, 1.0, abs(u))
            return (WIDE * 1.06 * r * math.sin(angle) * (2 - flat), MIDDLE + LONG * k - back, 0.105 + HIGH * r * math.cos(angle))
        put(f"band_{n}", "shell", grown(shape, 90, 26, 0.036))
        k = a + (b - a) * 0.72
        r = math.sqrt(1 - k * k)
        for angle, size in ((0, 1.0), (0.72, 0.75), (-0.72, 0.75)):
            at = Vector((WIDE * 1.10 * r * math.sin(angle), MIDDLE + LONG * k, 0.105 + HIGH * 1.02 * r * math.cos(angle)))
            put(f"band_{n}", "horn", thorn(at, (math.sin(angle), -0.5, math.cos(angle)), 0.062 * size * chance.uniform(0.8, 1.2), 0.030 * size, 0.5))
    # it hides its head under the edge of the shell
    put("head", "flesh", lump((0, 0.420, 0.130), (0.092, 0.105, 0.060)))
    put("head", "shell", lump((0, 0.430, 0.160), (0.098, 0.098, 0.046)))
    for s in (-1, 1):
        put("head", "orange", lump((s * 0.056, 0.478, 0.182), (0.024, 0.024, 0.017)))
        put("head", "horn", cable([(s * 0.055, 0.480, 0.105), (s * 0.075, 0.550, 0.092), (s * 0.022, 0.600, 0.085)], [0.026, 0.022, 0.006], 14, 8))
    for i, points in enumerate(LEGS):
        limb(put, chance, i, *points, thick=0.046, bulge=1.05, spur=0, claw=0.3)
        for k in (-1, 0, 1):
            toe = points[2]
            put(f"shin_{i}", "horn", cable([toe + Vector((0, k * 0.022, 0.030)), toe + Vector((0.016 * (1 if toe.x > 0 else -1), k * 0.034 + 0.012, 0.006))], [0.016, 0.006], 10, 5))
    return lumps


bones = {
    "body": ((0, -0.02, 0.150), (0, 0.250, 0.150), None),
    "head": ((0, 0.360, 0.130), (0, 0.540, 0.110), "body"),
}
for n in range(5):
    bones[f"band_{n}"] = ((0, 0.28 - 0.15 * n, 0.105), (0, 0.38 - 0.15 * n, 0.105), "body")
for i, (hip, knee, toe) in enumerate(LEGS):
    bones[f"thigh_{i}"] = (hip, knee, "body")
    bones[f"shin_{i}"] = (knee, toe, f"thigh_{i}")


def weigh(part, p):
    return {part: 1.0}


def ember(part, stuff, p):
    if part == "body" and stuff == "flesh":
        return smooth_step(0.10, 0.17, p.z) * (0.04 + 1.0 * max(0, 0.36 + noise.noise(p * 13) + 0.4 * noise.noise(p * 40)))
    return 0.0


STRIDE = 0.24


def walk(t):
    """It heaves itself along: a foot at a time on each side, the shell rolling over the feet that stand."""
    turn = 2 * math.pi
    pose = {
        "body": (turned((0, 1, 0), 0.055 * math.sin(turn * t)) @ turned((1, 0, 0), 0.025 * math.sin(2 * turn * t)) @ turned((0, 0, 1), 0.03 * math.sin(turn * t)), (0.012 * math.sin(turn * t), 0, 0.012 * math.sin(2 * turn * t + 0.8))),
        "head": (turned((1, 0, 0), 0.10 * math.sin(2 * turn * t + 1.5)) @ turned((0, 0, 1), -0.10 * math.sin(turn * t)), (0, 0, 0)),
    }
    for n in range(5):  # a wave runs along the bands
        w = 2 * turn * t + 1.1 * n
        pose[f"band_{n}"] = (turned((1, 0, 0), 0.075 * math.sin(w)) @ turned((0, 1, 0), 0.05 * math.sin(turn * t + 0.8 * n)), (0, 0.022 * math.cos(w), 0.010 * math.sin(w)))
    for i, (*_, toe) in enumerate(LEGS):
        at = t + (0 if i in (0, 2, 4) else 0.5) + (i % 3) * 0.10
        reach(bones, pose, f"thigh_{i}", f"shin_{i}", toe, tread(at, toe, STRIDE, 0.055, 0.68))
    return pose


def death(t):
    """It is heaved over the edge of its shell, lands on its back, rocks, and its feet go limp."""
    over = smooth_step(0.05, 0.62, t)
    rock = 0.22 * math.sin((t - 0.62) * 17) * (1 - t) / 0.38 if t > 0.62 else 0.0
    pose = {"body": (turned((0, 1, 0), 0.0), (0, 0, 0)), "head": (turned((1, 0, 0), 0.25 * math.sin(math.pi * over)), (0, 0, 0))}
    for i, (*_, toe) in enumerate(LEGS):
        reach(bones, pose, f"thigh_{i}", f"shin_{i}", toe, toe)
    kick = 0.45 * math.sin(t * 38) * smooth_step(0.35, 0.55, t) * (1 - smooth_step(0.75, 0.98, t))
    end = {"head": (turned((1, 0, 0), 0.55) @ turned((0, 0, 1), 0.35), (0, -0.02, 0))}
    for i in range(6):
        curl(bones, end, f"thigh_{i}", f"shin_{i}", 0.10 - 0.18 * (i % 3) + kick * (-1) ** i, 0.75 + 0.2 * (i % 2))
    pose = blend(pose, end, smooth_step(0.15, 0.85, t))
    # (it turns about its middle; what is lowest at each angle says how high that has to be)
    angle = (math.pi - 0.20) * over + rock
    side, top = WIDE * 1.12 * abs(math.sin(angle)), HIGH * 0.98 * max(0, -math.cos(angle))
    low = math.hypot(side, top) if angle > math.pi / 2 else side
    pose["body"] = (turned((0, 0, 1), 0.25 * over) @ turned((0, 1, 0), angle), (0.10 * over, 0, max(0, low - 0.150) * smooth_step(0, 0.35, over)))
    return pose


make_creature("shellback", build, bones, weigh, ember, walk, death, budget=2700, height=0.18, distance=2.0, walk_frames=30, death_frames=22, voxel=0.0045, veins={"shell": (8, 0.05, 0.59)})
