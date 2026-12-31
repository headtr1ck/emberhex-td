"""The wraith: a hollow mask with long arms, and behind it nothing but a veil that fades away.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/wraith.py

The veil is see-through, so the exported skin has two materials: one solid, one blended.
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

chance = random.Random(29)
ARMS = [[Vector((s * x, y, z)) for x, y, z in ((0.085, 0.120, 0.330), (0.205, 0.180, 0.250), (0.150, 0.350, 0.215))] for s in (1, -1)]
TAILS = [(-0.150, 0.30, 0.0), (-0.085, 0.42, 1.0), (0.0, 0.50, 2.0), (0.085, 0.38, 3.0), (0.150, 0.33, 4.0)]  # x, how far back, a seed


def veil(u, v):
    """The cloak: a hood in front, wider and lower towards its end."""
    a = u * math.radians(118 - 22 * v)
    r = 0.085 + 0.135 * smooth_step(0.0, 0.85, v)
    ripple = 0.022 * v * math.sin(a * 5.0 + 1.0) + 0.030 * v * noise.noise(Vector((u * 2.5, v * 2.0, 3)))
    r += ripple
    y = 0.175 - 0.44 * v - 0.13 * v * v * (0.5 + 1.3 * noise.noise(Vector((u * 4.2, 0.3, 8))))
    return Vector((r * math.sin(a), y, 0.330 - 0.10 * v * v + (r * 0.95) * math.cos(a)))


def build():
    lumps = []

    def put(part, stuff, bm):
        lumps.append((add(bm, stuff, smooth=True), part))

    put("veil", "veil", grown(veil, 90, 60, 0.013))
    for n, (x, far, seed) in enumerate(TAILS):  # rags that trail behind
        points = [Vector((x * 0.9, -0.16, 0.36 - 0.6 * abs(x))), Vector((x * 1.25, -0.16 - far * 0.45, 0.335 - 0.7 * abs(x))), Vector((x * 1.35 + 0.02 * math.sin(seed * 2), -0.16 - far, 0.27 - 0.5 * abs(x)))]

        def rag(u, v, points=points):
            q = points[0].lerp(points[1], min(1, v * 2)) if v < 0.5 else points[1].lerp(points[2], v * 2 - 1)
            w = 0.042 * (1 - 0.85 * v) * (1 + 0.3 * math.sin(v * 9 + points[0].x * 40))
            return q + Vector((u * w, 0, 0.012 * math.sin(v * 8) - 0.012 * u * u))
        put("veil", "veil", grown(rag, 10, 40, 0.012))
    # what is solid: a skull like a mask, with a crest, over a chain of ribs
    put("head", "shell", lump((0, 0.225, 0.365), (0.062, 0.085, 0.060)))
    put("head", "shell", cable([(0, 0.300, 0.350), (0, 0.235, 0.425), (0, 0.120, 0.450), (0, 0.000, 0.485)], [0.022, 0.028, 0.020, 0.005], 16, 10))
    put("head", "shell", cable([(0, 0.255, 0.335), (0, 0.290, 0.290), (0, 0.285, 0.235)], [0.040, 0.026, 0.006], 16, 8))
    for s in (-1, 1):
        put("head", "violet", lump((s * 0.034, 0.292, 0.362), (0.017, 0.016, 0.025), s * 0.4))
        put("head", "violet", lump((s * 0.036, 0.232, 0.412), (0.012, 0.032, 0.012), s * 0.2))
        put("head", "shell", cable([(s * 0.045, 0.250, 0.385), (s * 0.090, 0.150, 0.425), (s * 0.120, 0.020, 0.460)], [0.020, 0.015, 0.004], 12, 8))
    put("core", "shell", cable([(0, 0.170, 0.345), (0, 0.060, 0.340), (0, -0.060, 0.325), (0, -0.170, 0.300)], [0.026, 0.024, 0.017, 0.005], 14, 10))
    put("core", "violet", lump((0, 0.060, 0.300), (0.034, 0.050, 0.034)))
    for n, (hip, elbow, hand) in enumerate(ARMS):
        put(f"arm_{n}", "shell", cable([hip, hip.lerp(elbow, 0.5) + Vector((0, 0, 0.022)), elbow], [0.026, 0.017, 0.013], 12, 8))
        put(f"hand_{n}", "shell", cable([elbow, elbow.lerp(hand, 0.55) + Vector((0, 0, 0.014)), hand], [0.013, 0.014, 0.012], 12, 8))
        s = 1 if n == 0 else -1
        for k in (-1, 0, 1):
            put(f"hand_{n}", "horn", cable([hand, hand + Vector((s * 0.005 + k * 0.030, 0.060, 0.012)), hand + Vector((-s * 0.012 + k * 0.040, 0.125, -0.040))], [0.010, 0.0085, 0.004], 10, 6))
    return lumps


bones = {
    "core": ((0, 0.100, 0.330), (0, 0.250, 0.330), None),
    "head": ((0, 0.170, 0.350), (0, 0.310, 0.350), "core"),
    "back_0": ((0, 0.050, 0.350), (0, -0.120, 0.350), "core"),
    "back_1": ((0, -0.120, 0.350), (0, -0.280, 0.320), "back_0"),
}
for n, (x, far, _) in enumerate(TAILS):
    bones[f"rag_{n}"] = ((x, -0.260, 0.310), (x * 1.3, -0.16 - far * 0.65, 0.290), "back_1")
    bones[f"end_{n}"] = ((x * 1.3, -0.16 - far * 0.65, 0.290), (x * 1.35, -0.16 - far, 0.270), f"rag_{n}")
for n, (hip, elbow, hand) in enumerate(ARMS):
    bones[f"arm_{n}"] = (hip, elbow, "core")
    bones[f"hand_{n}"] = (elbow, hand, f"arm_{n}")


def weigh(part, p):
    if part != "veil":
        return {part: 1.0}
    a = smooth_step(0.11, 0.00, p.y)
    b = smooth_step(-0.06, -0.18, p.y)
    c = smooth_step(-0.22, -0.32, p.y)
    n, (x, far, _) = min(enumerate(TAILS), key=lambda k: abs(k[1][0] * 1.25 - p.x))
    d = smooth_step(-0.16 - far * 0.52, -0.16 - far * 0.78, p.y)
    return {"core": 1 - a, "back_0": a - a * b, "back_1": a * b * (1 - c), f"rag_{n}": a * b * c * (1 - d), f"end_{n}": a * b * c * d}


def ember(part, stuff, p):
    if part == "veil":
        fold_ = 0.5 + 0.5 * math.sin(math.atan2(p.x, p.z - 0.30) * 11 + 5 * noise.noise(p * 6))
        rim = smooth_step(0.045, 0.0, abs(noise.noise(p * 5 + Vector((2, 7, 1)))))
        return 0.02 + (0.95 * fold_**5 + 0.35 * rim) * smooth_step(0.20, -0.05, p.y)
    return 0.0


def fade(part, stuff, p):
    if part != "veil":
        return 1.0
    gone = smooth_step(0.13, -0.50, p.y)
    holes = smooth_step(0.05, 0.40, noise.noise(p * 11)) * smooth_step(0.05, -0.2, p.y)
    return max(0.04, (0.86 - 0.60 * gone) * (1 - 0.7 * holes))


def walk(t):
    """It glides, hands out in front of it; the veil runs in waves."""
    turn = 2 * math.pi
    pose = {
        "core": (turned((1, 0, 0), 0.05 * math.sin(turn * t)) @ turned((0, 1, 0), 0.06 * math.sin(turn * t + 0.8)), (0.012 * math.sin(turn * t), 0, 0.035 * math.sin(turn * t + 2.0))),
        "head": (turned((0, 0, 1), 0.16 * math.sin(turn * t + 1.0)) @ turned((1, 0, 0), 0.07 * math.sin(2 * turn * t)), (0, 0, 0)),
        "back_0": (turned((1, 0, 0), 0.13 * math.sin(turn * t - 0.7)) @ turned((0, 0, 1), 0.09 * math.sin(turn * t - 0.5)), (0, 0, 0)),
        "back_1": (turned((1, 0, 0), 0.18 * math.sin(turn * t - 1.6)) @ turned((0, 0, 1), 0.13 * math.sin(turn * t - 1.4)), (0, 0, 0)),
    }
    for n in range(len(TAILS)):
        for part, late, much in (("rag", 2.4, 0.24), ("end", 3.4, 0.38)):
            pose[f"{part}_{n}"] = (turned((1, 0, 0), much * math.sin(turn * t - late - n * 0.7)) @ turned((0, 0, 1), much * 0.7 * math.sin(turn * t - late + n)), (0, 0, 0))
    for n, s in ((0, 1), (1, -1)):
        w = turn * t + n * 2.2
        pose[f"arm_{n}"] = (turned((0, 0, 1), s * 0.14 * math.sin(w)) @ turned((1, 0, 0), 0.20 * math.sin(w + 0.6)), (0, 0, 0))
        pose[f"hand_{n}"] = (turned((0, 0, 1), s * 0.22 * math.sin(w - 0.8)) @ turned((1, 0, 0), 0.25 * math.sin(w - 0.4)), (0, 0, 0))
    return pose


def death(t):
    """It throws up its arms, is drawn together like smoke, and only the mask and arms fall down."""
    cry = math.sin(math.pi * min(1, t / 0.5))
    fall = smooth_step(0.30, 0.80, t) ** 1.3
    thin = smooth_step(0.10, 0.80, t)
    size = 1 - 0.80 * thin
    pose = {
        "core": (turned((0, 0, 1), 0.9 * fall) @ turned((1, 0, 0), 0.75 * cry * (1 - fall) - 0.15 * fall), (0.03 * fall, 0, 0.10 * cry * (1 - fall) - 0.285 * fall)),
        "head": (turned((1, 0, 0), 0.5 * cry * (1 - fall)) @ turned((0, 1, 0), 1.0 * fall), (0, 0, -0.005 * fall)),
        "back_0": (turned((1, 0, 0), -0.5 * cry * (1 - fall)), (0, 0, 0), (size, 1, size)),
        "back_1": (turned((1, 0, 0), -0.4 * cry * (1 - fall)), (0, 0, 0)),
    }
    for n in range(len(TAILS)):
        pose[f"rag_{n}"] = (turned((1, 0, 0), 0.7 * math.sin(t * 13 - n) * (1 - thin)), (0, 0, 0))
        pose[f"end_{n}"] = (turned((1, 0, 0), 0.9 * math.sin(t * 13 - n - 1) * (1 - thin)), (0, 0, 0))
    for n, s in ((0, 1), (1, -1)):
        pose[f"arm_{n}"] = (turned((1, 0, 0), 1.3 * cry * (1 - fall) + 0.20 * fall) @ turned((0, 0, 1), -s * 0.35 * fall), (0, 0, 0))
        pose[f"hand_{n}"] = (turned((1, 0, 0), 0.9 * cry * (1 - fall) + 0.10 * fall) @ turned((0, 0, 1), s * (0.3 + 0.4 * n) * fall), (0, 0, 0))
    return blend(walk(0), pose, smooth_step(0, 0.12, t))


make_creature("wraith", build, bones, weigh, ember, walk, death, budget=2800, height=0.30, distance=1.8, walk_frames=36, death_frames=22, voxel=0.0034, uneven=0.6, light="violet", fade=fade)
