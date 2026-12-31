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


# it stands on three hexes: the one they walk to, and two behind it
HEXES = ((0, 0), (-0.5, -0.866), (0.5, -0.866))
MIDDLE = (0, -0.577)


def cooler(x, y, k):
    """A cooling tower, the shape everyone knows."""
    at = move(x, y, 0.10) @ Matrix.Scale(k, 4)
    inner = [(z, r - 0.018) for z, r in reversed(TOWER[2:])]
    add(rings(TOWER + inner, 44), "pale", smooth="round", matrix=at)
    add(rings([(0.40, 0.086), (0.405, 0.086)], 24), "cyan", matrix=at)
    for z, r in ((0.045, 0.144), (0.455, 0.113)):
        add(rings([(z, r), (z + 0.004, r + 0.007), (z + 0.022, r + 0.005), (z + 0.026, r - 0.004)], 44), "dark", smooth="round", matrix=at)


def build():
    # ── a plate on each hex, and a round one where they meet ──
    for x, y in HEXES:
        add(rings([(0, 0.565), (0.055, 0.565), (0.095, 0.520)], 6, flat), "hull", bevel=0.010, matrix=move(x, y))
        add(band(0.515, 0.480, 0.088, 0.104, 6, flat), "cyan", matrix=move(x, y))
        add(rings([(0.09, 0.470), (0.112, 0.462)], 6, flat), "dark", bevel=0.006, matrix=move(x, y))
        for turn in around(6, 0):
            add(bolt((0, 0.545, 0.075), (0, 0.6, 1), 0.018), "steel", matrix=move(x, y) @ turn)
    # ── the front: the lock they want to get into ──
    add(rings([(0.10, 0.300), (0.150, 0.290), (0.165, 0.250), (0.165, 0.215), (0.118, 0.205)], 24), "hull", smooth="round", matrix=move(0, 0.06))
    add(rings([(0.112, 0.21), (0.120, 0.21)], 24), "black", smooth="round", matrix=move(0, 0.06))
    add(band(0.250, 0.222, 0.160, 0.176, 24), "cyan", smooth="round", matrix=move(0, 0.06))
    for turn in around(6, 0):  # its leaves, half open
        add(plate([(-0.095, 0.20), (0.095, 0.20), (0.02, 0.085), (-0.03, 0.085)], 0.018), "steel", bevel=0.004, matrix=move(0, 0.06, 0.128) @ turn)
    for x in (-1, 1):
        stripes(None, 0.30, 0.050, move(x * 0.355, 0.02, 0.1125) @ spin_z(90), 4)
        add(box((0.075, 0.075, 0.20), (x * 0.330, 0.285, 0.18)), "hull", bevel=0.012)
        add(box((0.050, 0.050, 0.030), (x * 0.330, 0.285, 0.292)), "cyan", bevel=0.006)
    # ── coolers at the sides and behind, fed by thick pipes ──
    for x in (-1, 1):
        cooler(x * 0.715, -0.965, 1.22)
        cooler(x * 0.330, -1.235, 0.98)
        add(cable([(x * 0.40, -0.60, 0.33), (x * 0.52, -0.62, 0.36), (x * 0.62, -0.68, 0.28), (x * 0.66, -0.78, 0.16)], 0.036, 14, 7), "steel", smooth=True)
        add(cable([(x * 0.22, -0.88, 0.33), (x * 0.26, -0.97, 0.35), (x * 0.30, -1.04, 0.26), (x * 0.31, -1.10, 0.16)], 0.030, 14, 7), "steel", smooth=True)
        trefoil(None, move(x * 0.785, -0.655, 0.113), 0.20)
    # ── in the middle, larger than all else, the core ──
    core = pivot("core", (*MIDDLE, 0.0))
    core.scale = (1.42, 1.42, 1.12)

    def put(bm, stuff, **more):
        add(bm, stuff, core, **more)

    put(rings([(0.0, 0.440), (0.10, 0.440), (0.135, 0.405)], 12, math.pi / 12), "hull", bevel=0.008)
    put(band(0.400, 0.370, 0.125, 0.142, 12, math.pi / 12), "cyan")
    # ── the pit the core stands in ──
    put(rings([(0.12, 0.36), (0.20, 0.35), (0.30, 0.285), (0.33, 0.27)], 12, math.pi / 12), "hull", bevel=0.008)
    put(rings([(0.33, 0.25), (0.345, 0.25)], 32), "cyan", smooth="round")
    put(band(0.275, 0.215, 0.325, 0.375, 36), "hull", smooth="round")
    put(rings([(0.33, 0.12), (0.40, 0.10), (0.46, 0.055)], 24), "dark", smooth="round")
    for turn in around(6, 0):
        vent(turn @ move(0, 0.318, 0.255) @ tilt(-50), core, 0.12, 0.09, 4)
    # ── between them: warning signs, and the pylons that hold the core ──
    for turn in around(3, 0):
        put(profile([(0.27, 0.12), (0.385, 0.12), (0.385, 0.25), (0.345, 0.62), (0.355, 0.95), (0.265, 1.16), (0.125, 1.24), (0.115, 1.19), (0.220, 1.10), (0.290, 0.93), (0.275, 0.62), (0.285, 0.35)], 0.085), "hull", bevel=0.010, matrix=turn)
        put(profile([(0.385, 0.30), (0.372, 0.62), (0.380, 0.90), (0.362, 0.90), (0.350, 0.62), (0.365, 0.30)], 0.030), "cyan", matrix=turn)
        for z, y in ((0.44, 0.325), (0.78, 0.322)):
            put(box((0.115, 0.115, 0.045), (0, y, z)), "dark", bevel=0.008, matrix=turn)
    # ── the cap ──
    put(rings([(1.13, 0.070), (1.17, 0.115), (1.22, 0.150), (1.26, 0.150), (1.29, 0.11)], 12, math.pi / 12), "hull", bevel=0.007)
    put(rings([(1.29, 0.095), (1.31, 0.095)], 24), "cyan", smooth="round")
    put(rings([(1.30, 0.080), (1.36, 0.055), (1.38, 0.030)], 12), "dark", bevel=0.005)
    put(between((0, 0, 1.37), (0, 0, 1.47), 0.010, 0.006, 8), "steel", smooth="round")
    put(ball(0.016, (0, 0, 1.478), (10, 6)), "cyan", smooth=True)
    # ── the core: a small sun on a column of light ──
    put(rings([(0.42, 0.050), (0.55, 0.030), (0.98, 0.030), (1.15, 0.050)], 20), "white", smooth="round")
    put(ball(0.170, (0, 0, 0.76), (32, 20)), "cyan", smooth=True)
    turning = pivot("spin", (0, 0, 0.76), core)
    for lean, r, thick in ((22, 0.252, 0.024), (-28, 0.212, 0.017)):
        at = roll(lean) @ tilt(lean * 0.5)
        add(torus(r, thick, 48, 8), "pale", turning, smooth=True, matrix=at)
        for turn in around(6, 0):
            add(box((0.080, 0.062, 0.070), (0, r, 0)), "dark", turning, bevel=0.010, matrix=at @ turn)
            add(box((0.050, 0.012, 0.036), (0, r + 0.030, 0)), "cyan", turning, matrix=at @ turn)


if __name__ == "__main__":
    make("reactor", build, height=0.45, distance=5.0, pose={"spin": (0, 0, 0, 35)})
