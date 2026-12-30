"""The rocket in flight, along +y with its middle at the origin."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *
from rockets import missile


def build():
    missile(None, move(0, -0.095, 0), 0.0215, 0.20, 10)
    add(lathe([(-0.112, 0.011), (-0.106, 0.014)], 8), "cyan", matrix=move())


if __name__ == "__main__":
    make("rocket", build, height=0.0, distance=0.55, small=True)
