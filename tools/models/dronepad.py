"""The drone pad: a raised landing pad with a drone on it, and later smaller pads all round."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *
from drone import drone


def landing(parent, at, r, thick=0.030, lamps=8):
    """A round plate with a marked circle, a cross and lamps along its edge."""
    add(rings([(0, r * 0.90), (thick * 0.6, r), (thick, r)], 28), "hull", parent, smooth="round", matrix=at)
    add(rings([(thick, r * 0.93), (thick + 0.004, r * 0.93)], 28), "dark", parent, matrix=at)
    add(band(r * 0.80, r * 0.71, thick + 0.003, thick + 0.009, 28), "cyan", parent, matrix=at)
    for turn in around(4, 0):
        add(box((r * 0.10, r * 0.22, 0.005), (0, r * 0.52, thick + 0.0055)), "yellow", parent, matrix=at @ turn)
    for turn in around(lamps, 180 / lamps):
        add(rings([(thick * 0.8, 0.012), (thick + 0.014, 0.010)], 6), "white", parent, matrix=at @ turn @ move(0, r * 0.95))


def build():
    # ── a low foot with a lift under the pad ──
    add(rings([(0, 0.30), (0.05, 0.30), (0.10, 0.24)], 6, flat), "hull", bevel=0.008)
    add(rings([(0.052, 0.303), (0.070, 0.285)], 6, flat), "cyan")
    for turn in around(6, 0):
        claw(turn, near=0.27, far=0.40, wide=0.09, top=0.09)
    for turn in around(3, 60):  # crossed struts of the lift
        add(between((-0.08, 0.17, 0.09), (0.08, 0.17, 0.20), 0.013, 0.013, 8), "steel", smooth="round", matrix=turn)
        add(between((0.08, 0.17, 0.09), (-0.08, 0.17, 0.20), 0.013, 0.013, 8), "steel", smooth="round", matrix=turn)
    add(rings([(0.09, 0.12), (0.20, 0.12)], 20), "dark", smooth="round")
    # ── the pad ──
    landing(None, move(0, 0, 0.195), 0.262, 0.035, 6)
    here = pivot("drone_0", (0, 0, 0.236))
    drone(here, move(), 1.25)
    # a small tower for whoever talks to them
    add(between((0.215, -0.265, 0.0), (0.215, -0.265, 0.34), 0.022, 0.016, 10), "dark", smooth="round")
    add(rings([(0.0, 0.030), (0.03, 0.048), (0.07, 0.048), (0.085, 0.030)], 8), "hull", bevel=0.004, matrix=move(0.215, -0.265, 0.32))
    add(rings([(0.036, 0.0495), (0.060, 0.0495)], 8), "cyan", matrix=move(0.215, -0.265, 0.32))
    add(between((0.215, -0.265, 0.40), (0.215, -0.265, 0.53), 0.005, 0.003, 6), "steel")
    add(ball(0.012, (0.215, -0.265, 0.535), (8, 6)), "white", smooth=True)

    # ── levels 2 and 3: smaller pads on arms, each with its drone ──
    def side(parent, turn, i):
        at = turn @ move(0, 0.365, 0.085)
        add(profile([(0.18, 0.05), (0.36, 0.05), (0.36, 0.09), (0.18, 0.13)], 0.08), "dark", parent, bevel=0.006, matrix=turn)
        add(rings([(0.0, 0.050), (0.09, 0.040)], 12), "dark", parent, smooth="round", matrix=turn @ move(0, 0.365))
        landing(parent, at, 0.130, 0.024, 3)
        own = pivot(f"drone_{i}", at @ Vector((0, 0, 0.030)), parent)
        drone(own, move(), 0.78)

    more = grown(2)
    side(more, spin_z(90), 1)
    side(more, spin_z(-90), 2)
    more = grown(3)
    side(more, spin_z(30), 3)
    side(more, spin_z(-30), 4)
    side(more, spin_z(150), 5)
    # ── level 4: white walls round the pad, and a radar ──
    more = grown(4)
    for a in (0, 60, 120, 180, 240, 300):
        turn = spin_z(a)
        add(profile([(0.262, 0.165), (0.290, 0.165), (0.310, 0.225), (0.302, 0.252), (0.286, 0.252), (0.272, 0.21)], 0.150), "pale", more, bevel=0.006, matrix=turn)
        add(box((0.10, 0.008, 0.016)), "cyan", more, matrix=turn @ move(0, 0.303, 0.205) @ tilt(-18))
    turning = pivot("spin", (0.215, -0.265, 0.45))
    more = grown(4, turning)
    at = move(0, 0.02, 0.02) @ tilt(-60)
    add(rings([(0.0, 0.020), (0.010, 0.060), (0.034, 0.100), (0.040, 0.100), (0.018, 0.056), (0.010, 0.012)], 20), "pale", more, smooth="round", matrix=at)
    add(rings([(0.010, 0.006), (0.055, 0.005)], 6), "steel", more, matrix=at)
    add(ball(0.014, (0, 0, 0.060), (8, 6)), "cyan", more, smooth=True, matrix=at)


if __name__ == "__main__":
    make("dronepad", build, height=0.24, distance=2.2, pose={"spin": (0, 0, 0, 70), "drone_0": (0.0, 0.10, 0.25, 20)})
