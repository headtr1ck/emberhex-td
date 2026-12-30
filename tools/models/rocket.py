"""The rocket in flight, along +y with its middle at the origin."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *
from rockets import missile


def build():
    missile(None, move(0, -0.095, 0), 0.0215, 0.20, 10)
    add(lathe([(-0.195, 0.001), (-0.150, 0.011), (-0.114, 0.0145)], 8), "cyan", smooth=True)
    add(lathe([(-0.150, 0.001), (-0.118, 0.0150)], 6), "white", smooth=True, matrix=move(0, 0, 0.003))


if __name__ == "__main__":
    make("rocket", build, height=0.0, distance=0.55, small=True)
