"""The swarmling: hardly more than a mouth on four legs. It is never alone.
Its shell is bright, as it is the smallest of all and would get lost on dark ground.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/swarmling.py
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

chance = random.Random(3)
LEGS = [
    [Vector((s * x, y, z)) for x, y, z in points]
    for s in (1, -1)
    for points in (
        ((0.032, 0.030, 0.060), (0.085, 0.055, 0.095), (0.120, 0.085, 0.004)),
        ((0.030, -0.030, 0.060), (0.080, -0.060, 0.105), (0.115, -0.100, 0.004)),
    )
]


def build():
    lumps = []

    def put(part, stuff, bm):
        lumps.append((add(bm, stuff, smooth=True), part))

    # a round front that is nearly all mouth, and a tail like a tadpole's
    put("body", "flesh", lump((0, 0.030, 0.072), (0.056, 0.064, 0.046)))
    put("tail", "flesh", cable([(0, -0.010, 0.074), (0, -0.065, 0.078), (0, -0.120, 0.094), (0, -0.175, 0.128)], [0.040, 0.026, 0.014, 0.004], 18, 10))
    put("body", "shell", arch((0, 0.045, 0.066), 0.063, 0.060, 0.090, 8, 1, 84, thick=0.013))
    put("body", "shell", arch((0, -0.015, 0.068), 0.054, 0.052, 0.062, -6, 2, 84, thick=0.013))
    put("tail", "shell", arch((0, -0.062, 0.072), 0.038, 0.040, 0.055, -10, 3, 84, thick=0.011))
    put("body", "horn", thorn((0, 0.010, 0.122), (0, -0.4, 1), 0.036, 0.011))
    for n, s in ((0, 1), (1, -1)):
        put("body", "orange", lump((s * 0.032, 0.074, 0.106), (0.017, 0.019, 0.013)))
        put(f"jaw_{n}", "horn", cable([(s * 0.036, 0.070, 0.054), (s * 0.078, 0.130, 0.056), (s * 0.056, 0.188, 0.056), (s * 0.010, 0.206, 0.052)], [0.018, 0.018, 0.012, 0.004], 14, 8))
    for i, points in enumerate(LEGS):
        limb(put, chance, i, *points, thick=0.0135, bulge=1.05, spur=0, claw=0.3)
    return lumps


bones = {
    "body": ((0, -0.01, 0.070), (0, 0.090, 0.070), None),
    "tail": ((0, -0.03, 0.074), (0, -0.160, 0.110), "body"),
    "jaw_0": ((0.036, 0.070, 0.054), (0.030, 0.150, 0.046), "body"),
    "jaw_1": ((-0.036, 0.070, 0.054), (-0.030, 0.150, 0.046), "body"),
}
for i, (hip, knee, toe) in enumerate(LEGS):
    bones[f"thigh_{i}"] = (hip, knee, "body")
    bones[f"shin_{i}"] = (knee, toe, f"thigh_{i}")


def weigh(part, p):
    return {part: 1.0}


def ember(part, stuff, p):
    blotch = max(0, 0.5 + noise.noise(p * 50))
    if stuff == "flesh" and part == "body":
        return smooth_step(0.080, 0.055, p.z) * smooth_step(0.05, 0.08, p.y) * (0.3 + 0.9 * blotch) + 0.7 * blotch * smooth_step(0.07, 0.10, p.z)
    if stuff == "flesh" and part == "tail":
        return 0.05 + 0.35 * blotch
    return 0.0


STRIDE = 0.26


def walk(t):
    """It bounds: front legs, hind legs, and a hop between."""
    turn = 2 * math.pi
    pose = {
        "body": (turned((1, 0, 0), 0.20 * math.sin(turn * t)), (0, 0, 0.018 + 0.022 * math.sin(turn * t - 1.2))),
        "tail": (turned((1, 0, 0), 0.35 * math.sin(turn * t - 1.4)) @ turned((0, 0, 1), 0.15 * math.sin(turn * t)), (0, 0, 0)),
    }
    for n, s in ((0, 1), (1, -1)):
        pose[f"jaw_{n}"] = (turned((0, 0, 1), -s * (-0.10 + 0.26 * math.sin(turn * t + 0.5))), (0, 0, 0))
    for i, (*_, toe) in enumerate(LEGS):
        at = t + (0.0 if i % 2 == 0 else 0.42) + (0.06 if i > 1 else 0)
        reach(bones, pose, f"thigh_{i}", f"shin_{i}", toe, tread(at, toe, STRIDE, 0.045, 0.45))
    return pose


def death(t):
    """It is flicked over and lies on its back."""
    over = smooth_step(0.0, 0.6, t)
    end = {"tail": (turned((1, 0, 0), -0.7), (0, 0, 0)), "jaw_0": (turned((0, 0, 1), -0.6), (0, 0, 0)), "jaw_1": (turned((0, 0, 1), 0.6), (0, 0, 0))}
    twitch = 0.4 * math.sin(t * 30) * smooth_step(0.4, 0.6, t) * (1 - smooth_step(0.7, 0.95, t))
    for i in range(4):
        curl(bones, end, f"thigh_{i}", f"shin_{i}", -0.2 + twitch, 1.3 - twitch)
    pose = blend(walk(0.0), end, over)
    start = walk(0.0)["body"]
    pose["body"] = (turned((0, 0, 1), 0.6 * over) @ turned((0, 1, 0), 2.9 * over) @ start[0].slerp(Quaternion(), over), Vector(start[1]) * (1 - over) + Vector((0.03 * over, 0, -0.018 * over + 0.10 * math.sin(math.pi * over))))
    return pose


make_creature("swarmling", build, bones, weigh, ember, walk, death, budget=800, height=0.08, distance=1.2, walk_frames=10, death_frames=14, texture=256, voxel=0.0024, uneven=0.4, tones={"shell": ((0.52, 0.13, 0.05), (0.28, 0.06, 0.025)), "horn": ((0.72, 0.55, 0.42), (0.42, 0.28, 0.22))})
