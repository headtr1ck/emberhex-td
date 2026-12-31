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


if __name__ == "__main__":
    make("mine", lambda: mine(None, move()), height=0.03, distance=0.55, small=True)
