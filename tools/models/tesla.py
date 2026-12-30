"""The tesla coil: copper windings under a steel ring and a ball, with lightning round them."""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *


def strokes(parent, n, r0, r1, z0, z1, thick, seed, start=0.0):
    """Lightning that leaps outwards, a stroke in each of n directions."""
    random.seed(seed)
    for turn in around(n, start):
        way = [(0, r0, z0)]
        for k in range(1, 5):
            f = k / 4
            way.append(((random.uniform(-0.05, 0.05) if k < 4 else 0), r0 + (r1 - r0) * f, z0 + (z1 - z0) * f + (random.uniform(-0.035, 0.035) if k < 4 else 0)))
        add(zigzag(way, thick), "spark", parent, matrix=turn)


def coil(parent, at, r, high, turns, ball_r):
    """A small coil with a ball."""
    add(rings([(0, r * 1.7), (0.03, r * 1.7), (0.05, r * 1.2)], 16), "dark", parent, smooth="round", matrix=at)
    s = [(0.05, r)]
    for k in range(turns):
        z = 0.055 + (high - 0.06) * k / turns
        d = (high - 0.06) / turns
        s += [(z, r), (z + d * 0.2, r * 1.18), (z + d * 0.75, r * 1.18), (z + d * 0.95, r)]
    add(rings(s, 16), "copper", parent, smooth="round", matrix=at)
    add(ball(ball_r, (0, 0, high + ball_r * 0.7), (16, 10)), "violet", parent, smooth=True, matrix=at)


def build():
    # ── a round foot of heavy plates, with insulators ──
    add(rings([(0, 0.40), (0.04, 0.40), (0.075, 0.355), (0.10, 0.30)], 12, math.pi / 12), "hull", bevel=0.006)
    add(band(0.335, 0.318, 0.07, 0.098, 12, math.pi / 12), "violet")
    for turn in around(6, 0):
        claw(turn, near=0.33, far=0.485, wide=0.095, top=0.10)
    add(rings([(0.09, 0.245), (0.14, 0.23), (0.15, 0.19)], 32), "dark", smooth="round")
    s = []
    for k in range(3):
        z = 0.145 + k * 0.032
        s += [(z, 0.135), (z + 0.006, 0.195 - k * 0.018), (z + 0.016, 0.195 - k * 0.018), (z + 0.026, 0.135)]
    add(rings(s, 32), "pale", smooth="round")
    # ── the windings, wide below and narrow on top ──
    s, turns = [], 13
    for k in range(turns):
        z, d = 0.245 + k * 0.0265, 0.0265
        r = 0.128 - 0.045 * k / turns
        s += [(z, r - 0.012), (z + d * 0.15, r), (z + d * 0.75, r), (z + d * 0.95, r - 0.012)]
    add(rings(s, 28), "copper", smooth="round")
    for turn in around(3, 30):  # rods that hold the top
        add(between((0, 0.165, 0.16), (0, 0.115, 0.60), 0.011, 0.009, 8), "dark", smooth="round", matrix=turn)
    # ── the ring and the ball ──
    add(rings([(0.585, 0.10), (0.60, 0.13), (0.625, 0.13), (0.64, 0.10)], 28), "dark", smooth="round")
    add(torus(0.175, 0.047, 36, 12), "steel", smooth=True, matrix=move(0, 0, 0.665))
    for turn in around(4, 45):
        add(box((0.022, 0.12, 0.022), (0, 0.10, 0.655)), "dark", matrix=turn, bevel=0.003)
    add(rings([(0.63, 0.045), (0.72, 0.030)], 16), "copper", smooth="round")
    add(ball(0.082, (0, 0, 0.775), (24, 14)), "violet", smooth=True)
    pivot("muzzle_0", (0, 0, 0.775))
    turning = pivot("spin", (0, 0, 0.70))
    strokes(turning, 3, 0.07, 0.40, 0.08, -0.10, 0.013, 4)

    # ── level 2: three small coils round the large one ──
    more = grown(2)
    for turn in around(3, 180):
        coil(more, turn @ move(0, 0.285, 0.095), 0.036, 0.20, 6, 0.042)
    # ── level 3: a second, wider ring below the first ──
    more = grown(3)
    add(torus(0.255, 0.030, 40, 10), "steel", more, smooth=True, matrix=move(0, 0, 0.545))
    add(torus(0.255, 0.012, 40, 6), "violet", more, smooth=True, matrix=move(0, 0, 0.577))
    for turn in around(3, 90):
        add(box((0.026, 0.15, 0.020), (0, 0.175, 0.545)), "dark", more, bevel=0.004, matrix=turn)
    more = grown(3, turning)
    strokes(more, 3, 0.07, 0.44, 0.08, 0.02, 0.012, 9, 60)
    # ── level 4: a white crown of points, and more small coils ──
    more = grown(4)
    for turn in around(6, 30):
        add(profile([(0.185, 0.655), (0.245, 0.655), (0.295, 0.76), (0.285, 0.875), (0.245, 0.775), (0.195, 0.715)], 0.034), "pale", more, bevel=0.006, matrix=turn)
        add(ball(0.020, (0, 0.285, 0.885), (10, 6)), "spark", more, smooth=True, matrix=turn)
    for turn in around(3, 0):
        coil(more, turn @ move(0, 0.285, 0.095), 0.036, 0.20, 6, 0.042)
    add(torus(0.090, 0.012, 28, 6), "pale", more, smooth=True, matrix=move(0, 0, 0.775))


if __name__ == "__main__":
    make("tesla", build, height=0.40, distance=2.45, pose={"spin": (0, 0, 0, 50)})
