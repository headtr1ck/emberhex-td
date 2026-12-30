"""The mortar: a short, fat tube that points up, with its shells standing ready beside it."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *


def shell(parent, at, k=1.0):
    """A bomb standing on its tail: fins, fat body, yellow nose."""
    at = at @ Matrix.Scale(k, 4)
    for turn in around(4, 45):
        add(plate([(0.012, 0), (0.050, 0), (0.050, 0.035), (0.020, 0.065)], 0.006), "steel", parent, matrix=at @ turn @ move(0, 0.003, 0) @ tilt(90))
    add(rings([(0.0, 0.016), (0.045, 0.020), (0.075, 0.050), (0.15, 0.056), (0.165, 0.056)], 18), "steel", parent, smooth="round", matrix=at)
    add(rings([(0.165, 0.056), (0.185, 0.054)], 18), "black", parent, smooth="round", matrix=at)
    add(rings([(0.185, 0.054), (0.215, 0.044), (0.245, 0.024), (0.258, 0.008)], 18), "yellow", parent, smooth="round", matrix=at)


def build():
    # ── the foot: a round plate that takes the blow, on broad pads ──
    add(rings([(0, 0.43), (0.040, 0.43), (0.075, 0.39), (0.075, 0.30)], 40), "hull", smooth="round")
    add(band(0.402, 0.388, 0.05, 0.080), "cyan", smooth="round")
    for turn in around(8, 22.5):
        add(profile([(0.36, 0), (0.495, 0), (0.495, 0.03), (0.45, 0.065), (0.36, 0.105)], 0.13), "dark", bevel=0.008, matrix=turn)
        add(bolt((0, 0.465, 0.052), (0, 0.6, 0.8), 0.014), "steel", matrix=turn)
    add(rings([(0.07, 0.36), (0.115, 0.34), (0.135, 0.30)], 8, math.pi / 8), "hull", bevel=0.006)
    bearing(0.13, 0.27, high=0.035, teeth=24)

    head = pivot("head", (0, 0, 0.18))
    add(rings([(0, 0.29), (0.022, 0.29), (0.032, 0.275)], 40), "hull", head, smooth="round")
    bolts(12, 0.262, 0.034, head)
    # the cheeks that carry the tube
    for x in (-1, 1):
        side = [(-0.20, 0.03), (0.17, 0.03), (0.155, 0.10), (0.06, 0.235), (-0.05, 0.245), (-0.17, 0.12)]
        add(profile(side, 0.045), "hull", head, bevel=0.007, matrix=move(x * 0.192))
        add(rings([(-0.012, 0.070), (0.012, 0.070), (0.020, 0.058)], 20), "dark", head, smooth="round", matrix=move(x * 0.222, 0.0, 0.165) @ roll(90 * x))
        add(rings([(0.018, 0.028), (0.024, 0.028)], 6), "cyan", head, matrix=move(x * 0.222, 0.0, 0.165) @ roll(90 * x))
        for y, z in ((-0.13, 0.065), (0.115, 0.065)):
            add(bolt((x * 0.215, y, z), (x, 0, 0), 0.012), "steel", head)
    # what raises it: two rams in front
    for x in (-0.10, 0.10):
        add(between((x, 0.235, 0.045), (x, 0.185, 0.20), 0.020, 0.020, 12), "dark", head, smooth="round")
        add(between((x, 0.20, 0.15), (x, 0.150, 0.31), 0.012, 0.012, 10), "steel", head, smooth="round")
    # the first shells, on a rack behind
    add(box((0.30, 0.10, 0.022), (0, -0.300, 0.045)), "dark", head, bevel=0.005)
    add(box((0.30, 0.020, 0.018), (0, -0.348, 0.125)), "hull", head, bevel=0.004)
    for x in (-0.095, 0.0, 0.095):
        shell(head, move(x, -0.298, 0.055), 0.80)

    # ── the tube, turned so that +y is along it ──
    barrels = pivot("barrels", (0, -0.02, 0.150), head)
    barrels.rotation_euler = (math.radians(70), 0, 0)
    add(lathe([(-0.13, 0.05), (-0.11, 0.10), (-0.06, 0.135), (0.07, 0.140), (0.08, 0.128)], 32), "dark", barrels, smooth="round")
    tube(0.36, 0.122, 0.092, "hull", barrels, move(), 32, lip=0.022, deep=0.20)
    add(lathe([(0.20, 0.0915), (0.345, 0.0915)], 32), "black", barrels, smooth="round")  # soot: the mouth is a dark hole
    for y in (0.13, 0.22):
        add(lathe([(y - 0.014, 0.12), (y - 0.010, 0.136), (y + 0.010, 0.136), (y + 0.014, 0.12)], 32), "dark", barrels, smooth="round")
    add(lathe([(0.170, 0.1255), (0.186, 0.1255)], 32), "cyan", barrels, smooth="round")
    add(band(0.128, 0.120, 0.0, 0.004, 32), "cyan", barrels, matrix=move(0, 0.360, 0) @ tilt(-90))
    pivot("muzzle_0", (0, 0.37, 0), barrels)

    # ── level 2: more shells, on both sides ──
    more = grown(2, head)
    for x in (-1, 1):
        add(box((0.085, 0.22, 0.022), (x * 0.300, -0.05, 0.030)), "dark", more, bevel=0.005)
        add(box((0.018, 0.22, 0.018), (x * 0.345, -0.05, 0.115)), "hull", more, bevel=0.004)
        for y in (-0.12, 0.0):
            shell(more, move(x * 0.298, y + 0.01, 0.042), 0.85)
    # ── level 3: a heavier tube with recoil cylinders ──
    more = grown(3, barrels)
    for a in (35, 145, 215, 325):
        at = roll(a)
        add(lathe([(-0.02, 0.026), (0.17, 0.026), (0.18, 0.018)], 14), "dark", more, smooth="round", matrix=at @ move(0.158, 0, 0))
        add(lathe([(0.17, 0.013), (0.285, 0.013)], 10), "steel", more, smooth="round", matrix=at @ move(0.158, 0, 0))
        add(box((0.050, 0.030, 0.045), (0.150, 0.290, 0)), "hull", more, bevel=0.005, matrix=at)
    more = grown(3)
    for turn in around(8, 0):
        add(box((0.19, 0.055, 0.045)), "hull", more, bevel=0.010, matrix=turn @ move(0, 0.385, 0.095) @ tilt(-35))
        add(box((0.12, 0.014, 0.010), (0, 0, 0.022)), "cyan", more, matrix=turn @ move(0, 0.385, 0.095) @ tilt(-35))
    # ── level 4: a longer, wider mouth in white armour ──
    more = grown(4, barrels)
    add(lathe([(0.315, 0.13), (0.325, 0.168), (0.40, 0.180), (0.455, 0.180), (0.465, 0.170), (0.465, 0.125), (0.33, 0.125)], 32), "pale", more, smooth="round")
    add(lathe([(0.361, 0.1255), (0.455, 0.1255)], 32), "black", more, smooth="round")
    add(band(0.160, 0.150, 0.0, 0.004, 32), "cyan", more, matrix=move(0, 0.465, 0) @ tilt(-90))
    for turn in range(8):
        add(box((0.030, 0.085, 0.022), (0, 0.395, 0.180)), "dark", more, bevel=0.004, matrix=roll(turn * 45 + 22.5))
    more = grown(4, head)
    for x in (-1, 1):
        add(profile([(-0.12, 0.10), (0.10, 0.10), (0.05, 0.235), (-0.05, 0.265), (-0.13, 0.20)], 0.030), "pale", more, bevel=0.007, matrix=move(x * 0.238))


if __name__ == "__main__":
    make("mortar", build, height=0.32, distance=2.3, pose={"head": (0, 0, 0, 50), "barrels": (0, -0.07, 0, 0)})
