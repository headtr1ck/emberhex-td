"""The mine of the Shock Mines, as it lies on their belt: a violet ring and no horns."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from minelayer import *
from mine import belly


def build():
    charged(None, move())
    belly(None, move(), 0.082, "current")


if __name__ == "__main__":
    make("mine_shock", build, height=0.03, distance=0.55, small=True)
