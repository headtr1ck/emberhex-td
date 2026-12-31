"""The toxin sprayer: glass full of something green, a skull, and nozzles that spray it.

It grows from one nozzle to a wide boom between tall jars. Then it becomes a giant syringe
(Corrosion), a germ in a cradle (Plague), or two blowers in a bank of gas (Nerve Gas).
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *

STUFF["glass"] = ((0.46, 0.62, 0.55), 0.0, 0.10, 0.03)
STUFF["gas"] = ((0.42, 0.72, 0.26), 0.0, 0.95, 0.10)
STUFF["germ"] = ((0.16, 0.42, 0.05), 0.0, 0.40, 0.06)


def globe(parent, at, r):
    """A glass ball of poison in a cage, on a foot, with a filler cap."""
    add(rings([(0, r * 0.75), (0.03, r * 0.80), (0.05, r * 0.55)], 16), "dark", parent, smooth="round", matrix=at)
    add(ball(r, (0, 0, 0.03 + r), (14, 8)), "brew", parent, smooth=True, matrix=at)
    add(torus(r * 1.02, r * 0.085, 14, 4), "dark", parent, smooth=True, matrix=at @ move(0, 0, 0.03 + r))
    for k in range(2):
        add(torus(r * 1.02, r * 0.065, 14, 4), "dark", parent, smooth=True, matrix=at @ move(0, 0, 0.03 + r) @ spin_z(90 * k + 45) @ tilt(90))
    add(rings([(0.02 + r * 1.9, r * 0.42), (0.04 + r * 2.0, r * 0.42), (0.05 + r * 2.05, r * 0.26)], 12), "hull", parent, smooth="round", matrix=at)


def jar(parent, at, r, high):
    """A tall glass of poison, standing, with bars and a lid."""
    add(rings([(0, r * 1.12), (0.035, r * 1.12), (0.045, r)], 20), "dark", parent, smooth="round", matrix=at)
    add(rings([(0.03, r * 0.94), (high * 0.74, r * 0.94)], 20), "acid", parent, smooth="round", matrix=at)
    add(rings([(high * 0.73, r * 0.93), (high - 0.03, r * 0.93)], 20), "glass", parent, smooth="round", matrix=at)
    for turn in around(4, 45):
        add(box((0.016, 0.014, high - 0.04), (0, r * 0.98, high / 2)), "dark", parent, matrix=at @ turn)
    add(rings([(high - 0.04, r * 1.12), (high, r * 1.12), (high + 0.025, r * 0.8), (high + 0.03, r * 0.35), (high + 0.055, r * 0.35)], 20), "hull", parent, smooth="round", matrix=at)


def spout(parent, at, k=1.0):
    """A nozzle along +y with a fan-shaped mouth and a green drop in it."""
    at = at @ Matrix.Scale(k, 4)
    add(lathe([(0, 0.020), (0.045, 0.020), (0.05, 0.014), (0.07, 0.014)], 12), "steel", parent, smooth="round", matrix=at)
    add(lathe([(0.065, 0.016), (0.110, 0.034), (0.118, 0.034), (0.118, 0.026), (0.090, 0.014)], 14), "hull", parent, smooth="round", matrix=at)
    add(ball(0.031, (0, 0.120, 0), (12, 8)), "slime", parent, smooth=True, matrix=at)


def boom(parent, wide, at, nozzles, k=1.6):
    """A bar across with nozzles that fan out."""
    add(between((-wide, 0, 0), (wide, 0, 0), 0.026, 0.026, 14), "hull", parent, smooth="round", matrix=at)
    for x in (-wide, wide):
        add(ball(0.036, (x, 0, 0), (12, 8)), "dark", parent, smooth=True, matrix=at)
    for i in range(nozzles):
        spout(parent, at @ fanned(wide, 2 * i / (nozzles - 1) - 1), k)


def fanned(wide, x):
    """Where a nozzle sits on a boom: -1 and 1 are those at its ends."""
    x *= wide * 0.86
    return move(x) @ spin_z(-x * 80)


def trunk(parent, wide, up=0.0, size=0.205):
    """The body of the sprayer: its sloping back is where the skull is."""
    if up:
        add(rings([(0.02, 0.165), (0.05, 0.150), (up + 0.06, 0.130)], 24), "dark", parent, smooth="round")
    at = move(0, 0, up)
    add(profile([(-0.17, 0.03), (0.12, 0.03), (0.15, 0.08), (0.13, 0.225), (0.05, 0.250), (-0.15, 0.125)], wide, lambda y, z: 1 - 0.8 * max(0, z - 0.12)), "moss", parent, bevel=0.010, matrix=at)
    skull(parent, "pale", "black", at @ move(0, -0.052, 0.1885) @ tilt(32), size)


def germ(parent, at, r, spikes, knob=0.20, detail=(20, 12)):
    """A ball with knobs on stalks all over it."""
    add(ball(r, (0, 0, 0), detail), "germ", parent, smooth=True, matrix=at)
    for i in range(spikes):
        z = 1 - 2 * (i + 0.5) / spikes
        a = i * 2.39996
        way = Vector((math.sqrt(1 - z * z) * math.cos(a), math.sqrt(1 - z * z) * math.sin(a), z))
        add(between(way * r * 0.95, way * r * 1.30, r * 0.085, r * 0.06, 5), "acid", parent, smooth="round", matrix=at)
        add(ball(r * knob * 0.75, way * r * 1.34, (8, 5) if r > 0.1 else (6, 4)), "slime", parent, smooth=True, matrix=at)


def pots(parent, start, size, make_it):
    """Three stands at the edge, each with something on it."""
    for turn in around(3, start):
        add(rings([(0, 0.125), (0.075, 0.120), (0.09, 0.10)], 16), "hull", parent, smooth="round", matrix=turn @ move(0, 0.355) @ Matrix.Scale(size, 4))
        make_it(turn @ move(0, 0.355, 0.080))


def build():
    # ── the foot: a round sump with a green moat ──
    add(rings([(0, 0.40), (0.045, 0.40), (0.075, 0.365)], 9), "hull", bevel=0.008)
    add(band(0.345, 0.285, 0.060, 0.082, 36), "acid", smooth="round")
    add(rings([(0.05, 0.290), (0.10, 0.275), (0.13, 0.215)], 36), "dark", smooth="round")
    for turn in around(3, 0):
        for a in (-20, 20):
            claw(turn @ spin_z(a), near=0.34, far=0.485, wide=0.085, top=0.10)
    bearing(0.125, 0.185, high=0.035)

    head = pivot("head", (0, 0, 0.175))
    add(rings([(0, 0.195), (0.022, 0.195), (0.032, 0.18)], 32), "hull", head, smooth="round")
    barrels = pivot("barrels", (0, 0.13, 0.170), head)

    # ── level 1: one nozzle ──
    one, spray = until(2, head), until(2, barrels)
    trunk(one, 0.24, 0, 0.19)
    add(box((0.09, 0.10, 0.075), (0, 0.035, 0)), "dark", spray, bevel=0.009)
    spout(spray, move(0, 0.06, 0), 2.3)
    add(cable([(0.09, -0.02, 0.17), (0.17, 0.02, 0.20), (0.15, 0.14, 0.20), (0.03, 0.21, 0.185)], 0.019, 10, 6), "acid", one, smooth=True)
    pivot("muzzle_0", (0, 0.36, 0), barrels)

    # ── level 2: a boom of three, and globes of poison round the foot ──
    two, spray = grown(2, until(3, head)), grown(2, until(3, barrels))
    trunk(two, 0.27)
    add(box((0.10, 0.13, 0.075), (0, 0.045, 0)), "dark", spray, bevel=0.009)
    boom(spray, 0.265, move(0, 0.12, 0), 3, 1.9)
    for x in (-1, 1):  # hoses, full of green
        add(cable([(x * 0.10, -0.06, 0.12), (x * 0.185, -0.03, 0.19), (x * 0.205, 0.10, 0.215), (x * 0.150, 0.235, 0.180)], 0.018, 10, 6), "acid", two, smooth=True)
        muzzle(f"level_2_muzzle_{(x + 1) // 2}", move(0, 0.12) @ fanned(0.265, x) @ move(0, 0.118 * 1.9), barrels)
    pivot("level_2_muzzle_2", (0, 0.35, 0), barrels)
    more = grown(2, until(4))
    pots(more, 180, 1, lambda at: globe(more, at, 0.088))

    # ── level 3: raised, a wider boom with a long nozzle above it, between two tall jars ──
    three, spray = grown(3, until(4, head)), grown(3, until(4, barrels))
    trunk(three, 0.25, 0.13)
    up = move(0, 0, 0.12)
    add(box((0.12, 0.15, 0.12), (0, 0.045, 0.02)), "dark", spray, bevel=0.009, matrix=up)
    boom(spray, 0.37, up @ move(0, 0.12, -0.02), 5, 1.7)
    add(lathe([(0.10, 0.045), (0.20, 0.045), (0.21, 0.032), (0.30, 0.032)], 16), "steel", spray, smooth="round", matrix=up @ move(0, 0, 0.055))
    spout(spray, up @ move(0, 0.26, 0.055), 2.2)
    for x in (-1, 1):
        add(box((0.14, 0.08, 0.05), (x * 0.16, -0.06, 0.06)), "dark", three, bevel=0.007)
        jar(three, move(x * 0.235, -0.07, 0.03), 0.082, 0.36)
        add(cable([(x * 0.235, -0.07, 0.43), (x * 0.235, 0.02, 0.47), (x * 0.20, 0.17, 0.40), (x * 0.16, 0.245, 0.29)], 0.020, 10, 6), "acid", three, smooth=True)
        muzzle(f"level_3_muzzle_{(x + 1) // 2}", move(0, 0.12, 0.10) @ fanned(0.37, x) @ move(0, 0.118 * 1.7), barrels)
    pivot("level_3_muzzle_2", (0, 0.54, 0.175), barrels)
    hinges("level_3_", barrels, rear=0.15)

    corrosion(head, barrels)
    plague(head, barrels)
    nerve_gas(head, barrels)


def corrosion(head, barrels):
    """A giant syringe of acid."""
    body, syringe = form(0, head), form(0, barrels)
    for y in (-0.13, 0.12):
        add(profile([(y - 0.035, 0.02), (y + 0.035, 0.02), (y + 0.025, 0.13), (y - 0.025, 0.13)], 0.26), "moss", body, bevel=0.008)
    add(box((0.20, 0.34, 0.05), (0, 0, 0.045)), "moss", body, bevel=0.008)
    at = move(0, -0.13, 0.085)
    r = 0.125
    add(lathe([(-0.02, r * 0.97), (0.30, r * 0.97)], 32), "acid", syringe, smooth="round", matrix=at)
    add(lathe([(-0.24, r * 0.96), (-0.06, r * 0.96)], 32), "glass", syringe, smooth="round", matrix=at)
    add(lathe([(-0.065, r * 0.985), (-0.015, r * 0.985)], 32), "black", syringe, smooth="round", matrix=at)
    for i, y in enumerate((0.04, 0.09, 0.14, 0.19, 0.24)):  # its scale, on top
        add(torus(r, 0.006, 20, 4, 110 if i % 2 else 60, 90 - (55 if i % 2 else 30)), "black", syringe, matrix=at @ move(0, y, 0) @ tilt(90))
    # the collar with its two grips, and the plunger pulled out
    add(lathe([(-0.265, r * 1.15), (-0.225, r * 1.15)], 32), "pale", syringe, smooth="round", matrix=at)
    add(box((0.40, 0.036, 0.085), (0, -0.245, 0)), "pale", syringe, bevel=0.010, matrix=at)
    add(box((0.045, 0.20, 0.045), (0, -0.33, 0)), "pale", syringe, bevel=0.008, matrix=at)
    add(lathe([(-0.445, 0.095), (-0.435, 0.105), (-0.415, 0.105), (-0.405, 0.095)], 28), "pale", syringe, smooth="round", matrix=at)
    # rods along it, the cone and the needle
    for turn in (75, 180, 285):
        add(lathe([(-0.24, 0.011), (0.31, 0.011)], 8), "steel", syringe, smooth="round", matrix=at @ roll(turn) @ move(0, 0, r * 1.10))
    add(lathe([(0.285, r * 1.15), (0.325, r * 1.15), (0.34, r * 0.95), (0.40, 0.058), (0.44, 0.050)], 32), "hull", syringe, smooth="round", matrix=at)
    add(lathe([(0.43, 0.036), (0.50, 0.032), (0.515, 0.017), (0.70, 0.014), (0.735, 0.003)], 14), "steel", syringe, smooth="round", matrix=at)
    add(lathe([(0.445, 0.042), (0.475, 0.042)], 16), "slime", syringe, smooth="round", matrix=at)
    add(ball(0.026, (0, 0.725, -0.016), (10, 8)), "slime", syringe, smooth=True, matrix=at)
    pivot("form_0_muzzle_0", (0, 0.60, 0.085), syringe)
    hinges("form_0_", syringe, rear=0.24)
    # what it is filled from
    more = form(0)
    pots(more, 180, 1, lambda at: globe(more, at, 0.088))


def plague(head, barrels):
    """A germ as large as the machine, held by claws; it is thrown in small pieces."""
    body, sling = form(1, head), form(1, barrels)
    add(rings([(0.02, 0.165), (0.06, 0.150), (0.09, 0.10)], 24), "moss", body, smooth="round")
    middle = (0, -0.03, 0.325)
    for turn in around(4, 45):
        add(cable([(0, 0.12, 0.04), (0, 0.235, 0.11), (0, 0.275, 0.24), (0, 0.235, 0.36)], [0.030, 0.027, 0.022, 0.012], 10, 5), "hull", body, smooth=True, matrix=move(0, -0.03) @ turn)
    turning = pivot("form_1_spin", middle, body)
    germ(turning, move(), 0.205, 32)
    # the thrower: a short trumpet with a germ in its mouth
    at = move(0, 0.0, -0.03) @ tilt(14)
    add(box((0.13, 0.16, 0.09), (0, 0.06, -0.01)), "moss", sling, bevel=0.009, matrix=at)
    add(lathe([(0.10, 0.060), (0.22, 0.060), (0.30, 0.080), (0.37, 0.118), (0.39, 0.118), (0.39, 0.100), (0.31, 0.06)], 26), "hull", sling, smooth="round", matrix=at)
    add(lathe([(0.15, 0.067), (0.19, 0.067)], 24), "acid", sling, smooth="round", matrix=at)
    germ(sling, at @ move(0, 0.385, 0), 0.066, 14, 0.26, (12, 8))
    pivot("form_1_muzzle_0", (0, 0.44, 0.08), sling)
    # and it spreads
    more = form(1)
    pots(more, 180, 0.72, lambda at: germ(more, at @ move(0.0, 0.01, 0.055), 0.070, 14, 0.26, (12, 8)))


def nerve_gas(head, barrels):
    """Two blowers that press gas out of wide horns in front, and a bank of it that creeps out all round."""
    body, blowers = form(2, head), form(2, barrels)
    trunk(body, 0.21, 0.02, 0.185)
    # (they lean back: air goes in above, gas comes out in front below)
    for i, x in enumerate((-0.270, 0.270)):
        at = move(x, -0.15, 0.10) @ tilt(-16)
        add(rings([(-0.20, 0.11), (-0.12, 0.185), (-0.06, 0.200), (0.045, 0.190), (0.065, 0.205), (0.085, 0.205), (0.085, 0.178), (0.0, 0.172)], 32), "moss", blowers, smooth="round", matrix=at)
        add(rings([(-0.045, 0.208), (-0.015, 0.208)], 32), "dark", blowers, smooth="round", matrix=at)
        add(rings([(0.0, 0.171), (0.004, 0.171)], 32), "brew", blowers, matrix=at)
        add(band(0.207, 0.176, 0.080, 0.094, 32), "pale", blowers, matrix=at)
        tilted = pivot(f"form_2_tilted_{i}", (x, -0.15, 0.10), blowers)
        tilted.rotation_euler = (math.radians(-16), 0, 0)
        turning = pivot(f"form_2_spin_{i}", (0, 0, 0.045), tilted)
        for turn in around(5, 36 * i):
            add(plate([(-0.022, 0.02), (0.022, 0.02), (0.060, 0.150), (0.030, 0.166), (-0.045, 0.160)], 0.008), "steel", turning, matrix=turn @ roll(22))
        add(rings([(-0.02, 0.046), (0.025, 0.046), (0.045, 0.020)], 18), "slime", turning, smooth="round")
        # the horn
        s = 1 if x > 0 else -1
        add(cable([(x, -0.12, -0.03), (x * 1.02, 0.02, -0.06), (x * 0.95, 0.13, -0.05)], [0.105, 0.085, 0.075], 16, 5), "dark", blowers, smooth=True)
        mouth = move(x * 0.95, 0.12, -0.05) @ spin_z(-9 * s) @ tilt(-6)
        add(lathe([(-0.01, 0.082), (0.03, 0.082), (0.10, 0.105), (0.17, 0.150), (0.185, 0.150), (0.185, 0.132), (0.10, 0.08)], 26), "hull", blowers, smooth="round", matrix=mouth)
        add(lathe([(0.12, 0.092), (0.125, 0.092)], 22), "slime", blowers, matrix=mouth)
        for a, b, c, k in ((0.0, 0.17, -0.01, 0.105), (0.075, 0.21, -0.05, 0.075), (-0.07, 0.22, -0.045, 0.070), (0.01, 0.265, -0.055, 0.080)):
            add(ball(k, (a, b, c), (12, 8)), "gas", blowers, smooth=True, matrix=mouth)
        muzzle(f"form_2_muzzle_{i}", mouth @ move(0, 0.22), blowers)
    hinges("form_2_", blowers, rear=0.19)
    # the gas: heaps that run into each other
    ground = form(2)
    for start, heap in ((180, 1.0), (128, 0.85), (232, 0.9), (75, 0.75), (290, 0.8)):
        for a, out, r in ((-15, 0.385, 0.075), (0, 0.375, 0.105), (14, 0.395, 0.080), (5, 0.440, 0.060), (-9, 0.435, 0.052), (24, 0.385, 0.050)):
            add(ball(r * heap, (0, out, r * heap * 0.45), (12, 7)), "gas", ground, smooth=True, matrix=spin_z(start + a))


if __name__ == "__main__":
    make("toxin", build, height=0.34, distance=2.7, pose={"head": (0, 0, 0, 50), "barrels": (0, -0.03, 0, 0)})
