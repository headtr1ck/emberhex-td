"""The mine: a flat dome with horns that set it off, and a warning ring."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *


def mine(parent, at, k=1.0):
    """About 0.2 wide, standing on the ground."""
    at = at @ Matrix.Scale(k, 4)
    add(rings([(0, 0.082), (0.014, 0.086), (0.022, 0.074)], 12), "dark", parent, smooth="round", matrix=at)
    add(rings([(0.022, 0.071), (0.034, 0.066)], 12), "cyan", parent, smooth="round", matrix=at)
    add(rings([(0.034, 0.064), (0.052, 0.052), (0.064, 0.032)], 10), "hull", parent, smooth=True, matrix=at)
    add(rings([(0.068, 0.029), (0.084, 0.025), (0.092, 0.012)], 8), "cyan", parent, smooth="round", matrix=at)
    add(rings([(0.058, 0.040), (0.070, 0.038), (0.074, 0.028)], 8), "dark", parent, smooth="round", matrix=at)
    for turn in around(6, 30):
        horn = at @ turn @ move(0, 0.052, 0.040) @ tilt(-58)
        add(rings([(0, 0.0150), (0.026, 0.0130)], 6), "dark", parent, smooth="round", matrix=horn)
        add(rings([(0.024, 0.0170), (0.046, 0.004)], 6), "red", parent, smooth="round", matrix=horn)


def belly(parent, at, r, lamp):
    """What one sees from below while it tumbles: a rim of steel, ribs, and a lamp in the middle."""
    down = at @ roll(180)
    add(rings([(-0.004, r * 0.97), (0.006, r * 0.90)], 12), "steel", parent, smooth="round", matrix=down)
    add(rings([(0.004, r * 0.80), (0.010, r * 0.74)], 12), "hull", parent, smooth="round", matrix=down)
    for turn in around(6):
        add(box((r * 0.10, r * 0.44, 0.008), (0, r * 0.56, 0.012)), "pale", parent, matrix=down @ turn)
    add(rings([(0.006, r * 0.42), (0.016, r * 0.36)], 12), "dark", parent, smooth="round", matrix=down)
    add(rings([(0.012, r * 0.26), (0.020, r * 0.20)], 10), lamp, parent, smooth="round", matrix=down)


def build():
    mine(None, move())
    belly(None, move(), 0.082, "cyan")


if __name__ == "__main__":
    make("mine", build, height=0.03, distance=0.55, small=True)
