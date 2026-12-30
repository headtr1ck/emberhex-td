"""The reactor, which all this is about: a burning core in turning rings, among its cooling towers."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *

TOWER = [(0, 0.150), (0.10, 0.128), (0.22, 0.108), (0.33, 0.100), (0.42, 0.104), (0.50, 0.116)]


def trefoil(parent, at, k):
    """The sign for radiation, lying flat."""
    add(rings([(0, 0.5 * k), (0.008, 0.5 * k)], 28), "yellow", parent, smooth="round", matrix=at)
    add(rings([(0.008, 0.09 * k), (0.013, 0.09 * k)], 14), "black", parent, smooth="round", matrix=at)
    for i in range(3):
        a0 = 60 + 120 * i
        arc = [math.radians(a0 + 60 * j / 6) for j in range(7)]
        add(plate([(0.15 * k * math.cos(a), 0.15 * k * math.sin(a)) for a in reversed(arc)] + [(0.43 * k * math.cos(a), 0.43 * k * math.sin(a)) for a in arc], 0.013), "black", parent, matrix=at)


def build():
    # ── the ground plate, in two steps ──
    add(panels(rings([(0, 0.69), (0.05, 0.69), (0.095, 0.635)], 12, math.pi / 12), lambda f: 0.3 < f.normal.z < 0.95, 0.014), "hull", bevel=0.006)
    add(band(0.632, 0.600, 0.085, 0.104, 12, math.pi / 12), "cyan")
    add(rings([(0.09, 0.595), (0.125, 0.585)], 12, math.pi / 12), "dark", bevel=0.006)
    for turn in around(12, 15):
        add(box((0.13, 0.07, 0.060), (0, 0.655, 0.035)), "dark", bevel=0.010, matrix=turn)
        add(bolt((0, 0.660, 0.066), (0, 0, 1), 0.016), "steel", matrix=turn)
    # ── the pit the core stands in ──
    add(rings([(0.12, 0.36), (0.20, 0.35), (0.30, 0.285), (0.33, 0.27)], 12, math.pi / 12), "hull", bevel=0.008)
    add(rings([(0.33, 0.25), (0.345, 0.25)], 32), "cyan", smooth="round")
    add(band(0.275, 0.215, 0.325, 0.375, 36), "hull", smooth="round")
    add(rings([(0.33, 0.12), (0.40, 0.10), (0.46, 0.055)], 24), "dark", smooth="round")
    for turn in around(6, 0):
        vent(turn @ move(0, 0.318, 0.255) @ tilt(-50), None, 0.12, 0.09, 4)
    # ── three cooling towers, the shape everyone knows ──
    for turn in around(3, 60):
        at = turn @ move(0, 0.465, 0.11)
        outer = TOWER
        inner = [(z, r - 0.018) for z, r in reversed(TOWER[2:])]
        add(rings(outer + inner, 44), "pale", smooth="round", matrix=at)
        add(rings([(0.40, 0.086), (0.405, 0.086)], 24), "cyan", matrix=at)
        for z, r in ((0.045, 0.144), (0.455, 0.113)):
            add(rings([(z, r), (z + 0.004, r + 0.007), (z + 0.022, r + 0.005), (z + 0.026, r - 0.004)], 44), "dark", smooth="round", matrix=at)
        for x in (-1, 1):  # pipes from the core
            add(cable([(x * 0.055, 0.28, 0.265), (x * 0.060, 0.335, 0.285), (x * 0.065, 0.375, 0.225), (x * 0.060, 0.385, 0.155)], 0.022, 12, 5), "steel", smooth=True, matrix=turn)
    # ── between them: warning signs, and the pylons that hold the core ──
    for turn in around(3, 0):
        trefoil(None, turn @ move(0, 0.485, 0.126) @ turn.inverted(), 0.185)
        add(profile([(0.27, 0.12), (0.385, 0.12), (0.385, 0.25), (0.345, 0.62), (0.355, 0.95), (0.265, 1.16), (0.125, 1.24), (0.115, 1.19), (0.220, 1.10), (0.290, 0.93), (0.275, 0.62), (0.285, 0.35)], 0.085), "hull", bevel=0.010, matrix=turn)
        add(profile([(0.385, 0.30), (0.372, 0.62), (0.380, 0.90), (0.362, 0.90), (0.350, 0.62), (0.365, 0.30)], 0.030), "cyan", matrix=turn)
        for z, y in ((0.44, 0.325), (0.78, 0.322)):
            add(box((0.115, 0.115, 0.045), (0, y, z)), "dark", bevel=0.008, matrix=turn)
    # ── the cap ──
    add(rings([(1.13, 0.070), (1.17, 0.115), (1.22, 0.150), (1.26, 0.150), (1.29, 0.11)], 12, math.pi / 12), "hull", bevel=0.007)
    add(rings([(1.29, 0.095), (1.31, 0.095)], 24), "cyan", smooth="round")
    add(rings([(1.30, 0.080), (1.36, 0.055), (1.38, 0.030)], 12), "dark", bevel=0.005)
    add(between((0, 0, 1.37), (0, 0, 1.47), 0.010, 0.006, 8), "steel", smooth="round")
    add(ball(0.016, (0, 0, 1.478), (10, 6)), "cyan", smooth=True)
    # ── the core: a small sun on a column of light ──
    add(rings([(0.42, 0.050), (0.55, 0.030), (0.98, 0.030), (1.15, 0.050)], 20), "white", smooth="round")
    add(ball(0.170, (0, 0, 0.76), (32, 20)), "cyan", smooth=True)
    turning = pivot("spin", (0, 0, 0.76))
    for lean, r, thick in ((18, 0.245, 0.017), (-24, 0.215, 0.012)):
        at = roll(lean) @ tilt(lean * 0.5)
        add(torus(r, thick, 48, 8), "steel", turning, smooth=True, matrix=at)
        for turn in around(6, 0):
            add(box((0.050, 0.040, 0.046), (0, r, 0)), "dark", turning, bevel=0.007, matrix=at @ turn)
            add(box((0.028, 0.010, 0.022), (0, r + 0.020, 0)), "cyan", turning, matrix=at @ turn)


if __name__ == "__main__":
    make("reactor", build, height=0.55, distance=3.6, pose={"spin": (0, 0, 0, 35)})
