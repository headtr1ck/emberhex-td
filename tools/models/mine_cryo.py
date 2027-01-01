"""The mine of the Cryo Mines, as it lies on their slip: a frozen star."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from minelayer import *
from mine import belly


def build():
    star(None, move())
    belly(None, move(), 0.070, "snow")


if __name__ == "__main__":
    make("mine_cryo", build, height=0.03, distance=0.55, small=True)
