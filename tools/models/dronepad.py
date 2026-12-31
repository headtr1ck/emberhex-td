"""The drone pad: from one landing pad to a small airfield, and then a hive with five cells (Swarm), two long
ramps (Hunters), or three pits round a store of bombs (Bombers). The drones themselves always fly."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *


def landing(parent, at, r, thick=0.030, lamps=8):
    """A round plate with a marked circle, a cross and lamps along its edge."""
    add(rings([(0, r * 0.90), (thick * 0.6, r), (thick, r)], 28), "hull", parent, smooth="round", matrix=at)
    add(rings([(thick, r * 0.93), (thick + 0.004, r * 0.93)], 28), "dark", parent, matrix=at)
    add(band(r * 0.80, r * 0.68, thick + 0.003, thick + 0.009, 28), "cyan", parent, matrix=at)
    for turn in around(4, 0):
        add(box((r * 0.14, r * 0.34, 0.005), (0, r * 0.34, thick + 0.0055)), "yellow", parent, matrix=at @ turn)
    for turn in around(lamps, 180 / lamps):
        add(rings([(thick * 0.8, 0.014), (thick + 0.018, 0.011)], 6), "white", parent, matrix=at @ turn @ move(0, r * 0.95))


def struts(parent, at, r, low, high):
    """The crossed struts of a lift."""
    add(rings([(low, r * 0.45), (high, r * 0.45)], 20), "dark", parent, smooth="round", matrix=at)
    for turn in around(3, 60):
        for x in (-0.3, 0.3):
            add(between((x * r, r * 0.65, low), (-x * r, r * 0.65, high), 0.013, 0.013, 8), "steel", parent, smooth="round", matrix=at @ turn)


def cab(parent, at, high):
    """A tower for whoever talks to the drones."""
    add(rings([(0, 0.060), (0.04, 0.050), (0.06, 0.034), (high, 0.028)], 10), "dark", parent, smooth="round", matrix=at)
    at = at @ move(0, 0, high)
    add(rings([(-0.02, 0.035), (0.02, 0.075), (0.035, 0.080)], 8), "hull", parent, bevel=0.004, matrix=at)
    add(rings([(0.033, 0.074), (0.080, 0.084)], 8), "cyan", parent, matrix=at)
    add(rings([(0.078, 0.092), (0.095, 0.092), (0.115, 0.050)], 8), "pale", parent, bevel=0.004, matrix=at)
    add(between((0, 0, 0.11), (0, 0, 0.24), 0.006, 0.004, 6), "steel", parent, matrix=at)
    add(ball(0.015, (0, 0, 0.245), (8, 6)), "white", parent, smooth=True, matrix=at)


def bomb(parent, at, k=1.0):
    """A fat bomb that stands on its fins."""
    at = at @ Matrix.Scale(k, 4)
    add(rings([(0.03, 0.022), (0.08, 0.050), (0.12, 0.062)], 14), "hull", parent, smooth="round", matrix=at)
    add(rings([(0.12, 0.063), (0.145, 0.063)], 14), "yellow", parent, smooth="round", matrix=at)
    add(rings([(0.145, 0.062), (0.185, 0.060)], 14), "hull", parent, smooth="round", matrix=at)
    add(rings([(0.185, 0.060), (0.225, 0.046), (0.252, 0.020), (0.258, 0.006)], 14), "red", parent, smooth="round", matrix=at)
    for turn in around(4, 45):
        add(box((0.006, 0.045, 0.070), (0, 0.040, 0.035)), "dark", parent, matrix=at @ turn)


def build():
    # ── a low foot: this stays ──
    add(rings([(0, 0.30), (0.05, 0.30), (0.10, 0.24)], 6, flat), "hull", bevel=0.008)
    add(rings([(0.052, 0.303), (0.070, 0.285)], 6, flat), "cyan")
    for turn in around(6, 0):
        claw(turn, near=0.27, far=0.40, wide=0.09, top=0.09)

    before = until(4)  # what the final forms put something else in the place of
    # ── level 1: one pad ──
    here = until(2)
    struts(here, move(), 0.26, 0.09, 0.20)
    landing(here, move(0, 0, 0.195), 0.262, 0.035, 6)

    # ── level 2: a pad for each of its two drones, and a tower ──
    here = grown(2, before)
    for x in (-1, 1):
        at = move(x * 0.255, -0.085)
        struts(here, at, 0.20, 0.03, 0.215)
        landing(here, at @ move(0, 0, 0.210), 0.222, 0.035, 6)
    here = grown(2, until(3))
    cab(here, move(0, 0.20, 0.05), 0.42)

    # ── level 3: a hall behind them with its gate open, the tower on its roof ──
    here = grown(3, before)

    def arch(r, low=0.0, n=9):
        return [(r * math.cos(math.pi * i / (n - 1)), low + r * 0.95 * math.sin(math.pi * i / (n - 1))) for i in range(n)]

    def vault(outer, near, far, stuff, inner=None):
        """A roof like half a barrel, along y. With `inner`, a hollow one."""
        shape = [(outer, 0)] + arch(outer, 0.05) + [(-outer, 0)]
        if inner:
            shape += [(-inner, 0)] + arch(inner, 0.05)[::-1] + [(inner, 0)]
        # (`plate` stands up; laid down, its thickness goes along y)
        add(plate(shape, far - near), stuff, here, matrix=move(0, far, 0.04) @ tilt(90), bevel=0.0 if inner else 0.006)

    vault(0.250, 0.12, 0.44, "hull")
    for y in (0.115, 0.235, 0.355):
        vault(0.268, y, y + 0.045, "pale", 0.235)
    vault(0.205, 0.108, 0.13, "cyan")
    vault(0.180, 0.102, 0.13, "black")
    cab(here, move(0, 0.29, 0.29), 0.24)
    for x in (-1, 1):
        add(rings([(0.0, 0.052), (0.24, 0.052), (0.28, 0.030)], 12), "pale", here, smooth="round", matrix=move(x * 0.335, 0.235, 0))
        add(band(0.056, 0.045, 0.16, 0.19, 12), "cyan", here, matrix=move(x * 0.335, 0.235, 0))

    # ── Swarm: a hive, five small cells round a tall stem ──
    here = form(0)
    add(rings([(0.09, 0.17), (0.16, 0.12), (0.30, 0.085), (0.52, 0.070)], 10), "hull", here, bevel=0.005)
    for z in (0.33, 0.41, 0.49):
        add(rings([(z, 0.092 - 0.05 * (z - 0.3)), (z + 0.03, 0.092 - 0.05 * (z - 0.3))], 10), "cyan", here)
    add(rings([(0.52, 0.07), (0.55, 0.115), (0.60, 0.115), (0.65, 0.06)], 10), "pale", here, bevel=0.005)
    add(ball(0.055, (0, 0, 0.665), (14, 10)), "cyan", here, smooth=True)
    for turn in around(5, 36):
        at = turn @ move(0, 0.335, 0.215)
        add(profile([(0.08, 0.14), (0.22, 0.20), (0.36, 0.21), (0.36, 0.17), (0.10, 0.07)], 0.070), "dark", here, bevel=0.006, matrix=turn)
        add(rings([(0, 0.115), (0.03, 0.152), (0.075, 0.152)], 6, flat), "hull", here, bevel=0.006, matrix=at)
        add(rings([(0.075, 0.130), (0.079, 0.130)], 6, flat), "dark", here, matrix=at)
        add(band(0.158, 0.128, 0.072, 0.092, 6, flat), "cyan", here, matrix=at)
        add(rings([(0.079, 0.055), (0.086, 0.055)], 6, flat), "yellow", here, matrix=at)

    # ── Hunters: two long ramps, side by side ──
    here = form(1)
    for x in (-1, 1):
        at = move(x * 0.180, -0.36, 0.090) @ tilt(20)
        long = 0.76
        add(box((0.270, long, 0.050), (0, long / 2, 0)), "hull", here, bevel=0.010, matrix=at)
        add(box((0.170, long * 0.97, 0.008), (0, long / 2, 0.028)), "dark", here, matrix=at)
        for side in (-1, 1):
            add(profile([(0.02, 0.0), (long + 0.02, 0.0), (long - 0.03, 0.075), (0.14, 0.075)], 0.034), "pale", here, bevel=0.005, matrix=at @ move(side * 0.125, 0, 0.0))
            add(box((0.014, long * 0.76, 0.012), (side * 0.125, long * 0.55, 0.076)), "cyan", here, matrix=at)
        for k in range(4):
            add(plate(CHEVRON, 0.010, 0.140), "yellow" if k == 3 else "cyan", here, matrix=at @ move(0, 0.17 + 0.155 * k, 0.031))
        # what the blast of the start runs up against, and the legs
        add(profile([(-0.03, -0.05), (0.03, -0.05), (0.0, 0.13), (-0.035, 0.13)], 0.250), "dark", here, bevel=0.007, matrix=move(x * 0.180, -0.365, 0.05) @ tilt(8))
        for y in (0.17, 0.29):
            for side in (-0.09, 0.09):
                add(between((x * 0.180 + side, y - 0.05, 0.0), (x * 0.180 + side, y, 0.09 + (y + 0.36) * 0.36), 0.018, 0.018, 8), "steel", here, smooth="round")
    # long darts between them, that go through armour
    for z in (0.20, 0.29):
        at = move(0, -0.05, z) @ tilt(20)
        add(lathe([(-0.26, 0.020), (-0.24, 0.038), (0.12, 0.038)], 12), "steel", here, smooth="round", matrix=at)
        add(lathe([(-0.17, 0.040), (-0.14, 0.040)], 12), "yellow", here, smooth="round", matrix=at)
        add(lathe([(0.12, 0.039), (0.18, 0.030), (0.34, 0.003)], 12), "red", here, smooth="round", matrix=at)

    # ── Bombers: three deep pits, and between them the bombs ──
    here = form(2)
    for turn in around(3, 0):
        at = turn @ move(0, 0.285, 0.03)
        eighth = math.pi / 8
        add(band(0.215, 0.160, 0.0, 0.21, 8, eighth), "hull", here, bevel=0.008, matrix=at)
        add(rings([(0.03, 0.165), (0.09, 0.165)], 8, eighth), "black", here, matrix=at)
        add(band(0.120, 0.085, 0.09, 0.10, 20), "cyan", here, matrix=at)
        for k in range(8):  # a warning edge
            for j in range(2):
                a0, a1 = (math.radians(45 * k + 22.5 * j + 22.5 + w) for w in (0, 22.5))
                r0, r1 = 0.168, 0.207
                flatten = math.cos(eighth)
                far = lambda a: 1.0 if round(math.degrees(a) - 22.5) % 45 == 0 else flatten
                pts = [(r * far(a) * math.cos(a), r * far(a) * math.sin(a)) for r, a in ((r0, a0), (r1, a0), (r1, a1), (r0, a1))]
                add(plate(pts, 0.007), "yellow" if j else "black", here, matrix=at @ move(0, 0, 0.21))
    add(rings([(0.09, 0.14), (0.16, 0.10), (0.19, 0.12), (0.22, 0.12)], 12), "dark", here, bevel=0.005)
    bomb(here, move(0, 0, 0.20), 1.25)
    for turn in around(3, 60):
        add(rings([(0.0, 0.085), (0.16, 0.075), (0.18, 0.085), (0.20, 0.085)], 12), "dark", here, smooth="round", matrix=turn @ move(0, 0.335))
        bomb(here, turn @ move(0, 0.335, 0.18), 1.15)


if __name__ == "__main__":
    make("dronepad", build, height=0.24, distance=2.2, pose={"form_0": (0, 0, 0, 0)})
