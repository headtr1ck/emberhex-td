"""The warden: a thin, tall thing on four stilts that holds a crown of glass over its flock.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/warden.py
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

chance = random.Random(9)
CROWN = Vector((0, -0.010, 0.700))
WIDE = 0.265
PLATES = 6
LEGS = [
    [Vector((s * x, y, z)) for x, y, z in points]
    for s in (1, -1)
    for points in (((0.040, 0.050, 0.330), (0.160, 0.150, 0.400), (0.200, 0.235, 0.004)), ((0.040, -0.050, 0.330), (0.160, -0.160, 0.390), (0.190, -0.250, 0.004)))
]


def build():
    lumps = []

    def put(part, stuff, bm):
        lumps.append((add(bm, stuff, smooth=True), part))

    # a body like a hanging drop, plated with chalk
    put("body", "void", cable([(0, 0, 0.210), (0, 0, 0.280), (0, 0, 0.360), (0, 0, 0.450), (0, 0, 0.520)], [0.018, 0.070, 0.100, 0.060, 0.026], 24, 12))
    for z, r, tall, n in ((0.385, 0.120, 0.135, 1), (0.300, 0.098, 0.120, 2)):
        for k in range(5):
            a = 2 * math.pi * k / 5 + n * 0.6

            def shape(u, v, a=a, z=z, r=r, tall=tall):
                w = a + u * 0.56 * (1 - 0.55 * v * v)
                out = r * (0.80 + 0.45 * v) + 0.012 * noise.noise(Vector((u, v * 2, a)))
                return Vector((out * math.cos(w), out * math.sin(w), z + tall * (0.45 - v) - 0.03 * (1 - abs(u)) * v))
            put("body", "chalk", grown(shape, 20, 14, 0.015))
    # a head without a face: a mask with one slit of light
    put("head", "void", lump((0, 0.020, 0.548), (0.056, 0.058, 0.064)))
    put("head", "chalk", grown(lambda u, v: Vector((0.076 * math.sin(u * 1.35) * (1 - 0.25 * v), 0.012 + 0.080 * math.cos(u * 1.35), 0.625 - 0.185 * v + 0.02 * u * u)), 24, 16, 0.013))
    put("head", "rose", lump((0, 0.094, 0.535), (0.011, 0.012, 0.042)))
    for s in (-1, 1):
        put("head", "rose", lump((s * 0.034, 0.086, 0.566), (0.018, 0.012, 0.009), -s * 0.4))
    # the arms go up and hold the crown
    for n, s in ((0, 1), (1, -1)):
        put("body", "chalk", cable([(s * 0.045, 0, 0.440), (s * 0.125, -0.005, 0.500), (s * 0.150, -0.010, 0.590), (s * WIDE * 0.96, -0.010, 0.685)], [0.024, 0.019, 0.017, 0.016], 14, 12))
    # a ring, and blades of glass standing out of it like the petals of a flower
    ring = [CROWN + Vector((WIDE * math.cos(a), WIDE * math.sin(a), 0)) for a in (2 * math.pi * i / 24 for i in range(25))]
    put("crown", "chalk", cable(ring, 0.016, 10, 2))
    for k in range(PLATES):
        a = 2 * math.pi * (k + 0.5) / PLATES
        d = Vector((math.cos(a), math.sin(a), 0))
        bm = rings([(-0.030, 0.026), (0.115, 0.058), (0.235, 0.004)], 4, math.pi / 4)
        bm.transform(Matrix.Translation(CROWN + d * WIDE) @ (d * 0.75 + Vector((0, 0, 0.62))).to_track_quat("Z", "Y").to_matrix().to_4x4() @ Matrix.Diagonal((1.35, 0.42, 1, 1)))
        put("crown", "glass", bm)
        put("crown", "rose", lump(CROWN + d * WIDE, 0.024))
    # it has a crest that shows from above
    for y, long in ((0.030, 0.090), (-0.010, 0.120), (-0.045, 0.090)):
        put("head", "glass", crystal((0, y, 0.590), (0, -0.55, 1), long, 0.020, 5, 0, 0.6))
    for i, (hip, knee, toe) in enumerate(LEGS):
        put(f"thigh_{i}", "void", cable([hip, hip.lerp(knee, 0.5), knee], [0.020, 0.017, 0.013], 14, 8))
        put(f"thigh_{i}", "chalk", cable([hip.lerp(knee, 0.3) + Vector((0, 0, 0.012)), hip.lerp(knee, 0.7) + Vector((0, 0, 0.016)), knee + Vector((0, 0, 0.010))], [0.014, 0.018, 0.012], 14, 8))
        put(f"shin_{i}", "chalk", cable([knee, knee.lerp(toe, 0.35), knee.lerp(toe, 0.7), toe], [0.015, 0.018, 0.011, 0.003], 14, 10))
        put(f"shin_{i}", "glass", crystal(knee, knee - toe, 0.085, 0.015, 6, 0.0, 0.6))
    return lumps


bones = {
    "body": ((0, 0, 0.300), (0, 0, 0.480), None),
    "head": ((0, 0.010, 0.500), (0, 0.010, 0.600), "body"),
    "crown": (tuple(CROWN), tuple(CROWN + Vector((0, 0, 0.15))), "body"),
}
for i, (hip, knee, toe) in enumerate(LEGS):
    bones[f"thigh_{i}"] = (hip, knee, "body")
    bones[f"shin_{i}"] = (knee, toe, f"thigh_{i}")


def weigh(part, p):
    return {part: 1.0}


def ember(part, stuff, p):
    if stuff == "rose":
        return 1.2
    if stuff == "void" and part == "body":
        return 0.75 * max(0, 0.35 + noise.noise(p * 20))
    if part == "crown" and stuff == "glass":
        return 0.80 * smooth_step(WIDE + 0.13, WIDE + 0.01, math.hypot(p.x, p.y))
    return 0.0


STRIDE = 0.36


def walk(t):
    """Slow, high steps, with the crown held level as if it were full of water."""
    turn = 2 * math.pi
    lean, nod = 0.07 * math.sin(turn * t), 0.05 * math.sin(2 * turn * t)
    pose = {
        "body": (turned((0, 1, 0), lean) @ turned((1, 0, 0), nod), (0.012 * math.sin(turn * t), 0, 0.016 * math.sin(2 * turn * t + 0.7))),
        "head": (turned((0, 0, 1), 0.22 * math.sin(turn * t + 0.6)), (0, 0, 0)),
        # the ring turns through its hands; after a cycle each blade is where the next one was
        "crown": (turned((1, 0, 0), -0.8 * nod) @ turned((0, 1, 0), -0.8 * lean) @ turned((0, 0, 1), t * 2 * math.pi / PLATES), (0, 0, 0)),
    }
    for i, (*_, toe) in enumerate(LEGS):
        reach(bones, pose, f"thigh_{i}", f"shin_{i}", toe, tread(t + {0: 0.0, 1: 0.25, 2: 0.5, 3: 0.75}[i], toe, STRIDE, 0.17, 0.66))
    return pose


def death(t):
    """Its legs slide apart, it sinks, and the crown tips off to one side."""
    down = smooth_step(0.10, 0.60, t)
    tip = smooth_step(0.30, 0.85, t)
    knock = 0.12 * math.sin(math.pi * min(1, max(0, (t - 0.80) / 0.2)))
    pose = {
        "body": (turned((1, 0, 0), -0.95 * tip) @ turned((0, 1, 0), 0.5 * tip), (0.04 * tip, 0.10 * tip, -0.215 * down - 0.02 * tip)),
        "head": (turned((1, 0, 0), -0.5 * tip), (0, 0, 0)),
        "crown": (turned((1, 0, 0), 0.40 * tip - knock) @ turned((0, 0, 1), 0.8 * tip), (0, 0.03 * tip, -0.05 * tip)),
    }
    for i, (*_, toe) in enumerate(LEGS):
        out = Vector((toe.x * 0.75, toe.y * 0.65, 0)) * down
        reach(bones, pose, f"thigh_{i}", f"shin_{i}", toe, toe + out)
    return blend(walk(0), pose, smooth_step(0, 0.12, t))


make_creature("warden", build, bones, weigh, ember, walk, death, budget=3400, height=0.40, distance=2.1, walk_frames=32, death_frames=22, voxel=0.0036, uneven=0.25, light="rose")
