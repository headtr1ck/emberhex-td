"""The rocket launcher: an open box of white rockets with red tips, aimed at the sky."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *


def missile(parent, at, r=0.040, long=0.42, sides=16):
    """A rocket along +y: engine bell, fins, white body with a dark band, red nose."""
    add(lathe([(-0.022, r * 0.75), (0.0, r * 0.5), (0.004, r)], sides), "dark", parent, smooth="round", matrix=at)
    add(lathe([(0.0, r), (long * 0.66, r)], sides), "pale", parent, smooth="round", matrix=at)
    add(lathe([(long * 0.58, r * 1.03), (long * 0.62, r * 1.03)], sides), "black", parent, smooth="round", matrix=at)
    add(lathe([(long * 0.66, r * 1.01), (long * 0.80, r * 0.92), (long * 0.92, r * 0.58), (long * 0.985, r * 0.20), (long, r * 0.04)], sides), "red", parent, smooth="round", matrix=at)
    for k in range(4):
        add(plate([(r * 0.9, 0.0), (r * 1.75, -0.012), (r * 1.75, 0.035), (r * 0.9, 0.085)], 0.007), "red", parent, matrix=at @ roll(45 + 90 * k) @ move(0, 0, -0.0035))


def rack(parent, at, across, up, r=0.043, long=0.44, gap=0.103):
    """An open box: floor, walls, a frame in front that the tips look out of, an exhaust block behind."""
    w, h = across * gap + 0.012, up * gap + 0.012
    add(box((w + 0.030, 0.31, 0.022), (0, 0.155, -h / 2 - 0.006)), "hull", parent, bevel=0.005, matrix=at)
    for x in (-1, 1):
        add(profile([(0.0, -h / 2), (0.31, -h / 2), (0.31, h / 2), (0.25, h / 2), (0.21, h * 0.12), (0.09, h * 0.12), (0.05, h / 2), (0.0, h / 2)], 0.020), "hull", parent, bevel=0.005, matrix=at @ move(x * (w / 2 + 0.006)))
    for y, stuff in ((0.012, "dark"), (0.290, "hull")):  # frames
        for x in (-1, 1):
            add(box((0.030, 0.040, h + 0.034), (x * (w / 2 + 0.006), y, 0)), stuff, parent, bevel=0.005, matrix=at)
            add(box((w + 0.030, 0.040, 0.020), (0, y, x * (h / 2 + 0.006))), stuff, parent, bevel=0.005, matrix=at)
        for i in range(1, across):
            add(box((0.012, 0.034, h), ((i - across / 2) * gap, y, 0)), stuff, parent, matrix=at)
        for i in range(1, up):
            add(box((w, 0.034, 0.012), (0, y, (i - up / 2) * gap)), stuff, parent, matrix=at)
    stripes(parent, w + 0.02, 0.028, at @ move(0, 0.290, h / 2 + 0.0165), 4, 0.004)
    for i in range(across):
        for j in range(up):
            missile(parent, at @ move((i - (across - 1) / 2) * gap, -0.01, (j - (up - 1) / 2) * gap), r * 0.93, long)


def build():
    # ── a broad foot on tracks of steel, like a gun carriage ──
    add(plate([(-0.22, -0.40), (0.22, -0.40), (0.29, -0.25), (0.29, 0.25), (0.22, 0.40), (-0.22, 0.40), (-0.29, 0.25), (-0.29, -0.25)], 0.11), "hull", bevel=0.014)
    for x in (-1, 1):
        add(profile([(-0.29, 0), (0.29, 0), (0.335, 0.045), (0.29, 0.13), (-0.29, 0.13), (-0.335, 0.045)], 0.115), "dark", bevel=0.010, matrix=move(x * 0.335))
        for k in range(7):
            add(box((0.105, 0.040, 0.014), (x * 0.335, -0.255 + k * 0.085, 0.133)), "hull", bevel=0.004)
        add(box((0.012, 0.44, 0.030), (x * 0.396, 0, 0.065)), "cyan")
    for y in (-0.325, 0.325):
        add(box((0.30, 0.012, 0.022), (0, y * 1.235, 0.055)), "cyan")
    vent(move(0, -0.27, 0.113), None, 0.20, 0.09)
    add(rings([(0.10, 0.235), (0.145, 0.215)], 32), "hull", smooth="round")
    bearing(0.145, 0.195, high=0.035)

    head = pivot("head", (0, 0, 0.19))
    add(rings([(0, 0.21), (0.022, 0.21), (0.032, 0.195)], 32), "hull", head, smooth="round")
    for x in (-1, 1):  # arms
        add(profile([(-0.15, 0.02), (0.09, 0.02), (0.05, 0.16), (-0.01, 0.235), (-0.09, 0.235), (-0.13, 0.15)], 0.036), "hull", head, bevel=0.007, matrix=move(x * 0.196))
        add(rings([(0, 0.044), (0.012, 0.044), (0.018, 0.036)], 18), "dark", head, smooth="round", matrix=move(x * 0.212, -0.05, 0.175) @ roll(90 * x))
        add(rings([(0.015, 0.018), (0.022, 0.018)], 8), "cyan", head, matrix=move(x * 0.212, -0.05, 0.175) @ roll(90 * x))
    for x in (-0.09, 0.09):  # rams
        add(between((x, 0.13, 0.03), (x, 0.105, 0.16), 0.018, 0.018, 12), "dark", head, smooth="round")
        add(between((x, 0.11, 0.13), (x, 0.09, 0.235), 0.011, 0.011, 10), "steel", head, smooth="round")

    barrels = pivot("barrels", (0, -0.05, 0.190), head)
    barrels.rotation_euler = (math.radians(38), 0, 0)
    rack(barrels, move(0, -0.13, 0.045), 3, 2)
    for i in range(6):
        pivot(f"muzzle_{i}", ((i % 3 - 1) * 0.103, 0.30, 0.045 + (0.5 - i // 3) * 0.103), barrels)

    # ── level 2: a box more on each side ──
    more = grown(2, barrels)
    for x in (-1, 1):
        rack(more, move(x * 0.300, -0.13, 0.020), 1, 2)
        add(between((x * 0.17, 0, 0.0), (x * 0.25, 0, 0.0), 0.030, 0.030, 12), "dark", more, smooth="round")
    # ── level 3: a dish that finds the target ──
    more = grown(3, head)
    add(between((0, -0.185, 0.02), (0, -0.325, 0.20), 0.020, 0.014, 12), "dark", more, smooth="round")
    at = move(0, -0.330, 0.215) @ tilt(-20)
    add(rings([(0.0, 0.020), (0.012, 0.070), (0.040, 0.115), (0.046, 0.115), (0.022, 0.066), (0.012, 0.015)], 24), "hull", more, smooth="round", matrix=at)
    add(rings([(0.012, 0.007), (0.070, 0.006)], 8), "steel", more, matrix=at)
    add(ball(0.017, (0, 0, 0.078), (10, 6)), "cyan", more, smooth=True, matrix=at)
    add(torus(0.115, 0.006, 24, 6), "cyan", more, smooth=True, matrix=at @ move(0, 0, 0.044))
    # ── level 4: two heavy rockets on top, between white armour ──
    more = grown(4, barrels)
    for x in (-0.208, 0.208):
        missile(more, move(x, -0.17, 0.165), 0.060, 0.60, 20)
        for y in (-0.02, 0.17):
            add(box((0.10, 0.035, 0.050), (x, y, 0.108)), "dark", more, bevel=0.005)
    for x in (-1, 1):
        add(profile([(-0.14, -0.08), (0.14, -0.08), (0.20, -0.02), (0.15, 0.115), (-0.10, 0.135), (-0.17, 0.05)], 0.026), "pale", more, bevel=0.007, matrix=move(x * 0.375, 0.0, 0.015))


if __name__ == "__main__":
    make("rockets", build, height=0.36, distance=2.45, pose={"head": (0, 0, 0, 50), "barrels": (0, -0.05, 0, 0)})
