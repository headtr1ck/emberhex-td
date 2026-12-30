"""The mine: a flat dome with horns that set it off, and a warning ring."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *


def mine(parent, at, k=1.0):
    """About 0.2 wide, standing on the ground."""
    at = at @ Matrix.Scale(k, 4)
    add(rings([(0, 0.082), (0.014, 0.086), (0.022, 0.074)], 12), "dark", parent, smooth="round", matrix=at)
    add(rings([(0.022, 0.071), (0.034, 0.066)], 12), "yellow", parent, smooth="round", matrix=at)
    add(rings([(0.034, 0.064), (0.052, 0.052), (0.064, 0.032)], 12), "hull", parent, smooth=True, matrix=at)
    add(rings([(0.063, 0.026), (0.074, 0.022), (0.078, 0.012)], 8), "red", parent, smooth="round", matrix=at)
    for turn in around(6, 30):
        horn = at @ turn @ move(0, 0.052, 0.040) @ tilt(-58)
        add(rings([(0, 0.0125), (0.026, 0.0105)], 6), "dark", parent, smooth="round", matrix=horn)
        add(rings([(0.026, 0.0125), (0.042, 0.003)], 6), "red", parent, smooth="round", matrix=horn)


if __name__ == "__main__":
    make("mine", lambda: mine(None, move()), height=0.03, distance=0.55, small=True)
