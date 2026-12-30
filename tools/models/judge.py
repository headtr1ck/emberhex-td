"""Puts a creature's pictures together for someone to judge who isn't told what it is.

    python3 tools/models/judge.py crawler c07

writes target/previews/judge/c07_a.png (front), _b (from above, as in the game), _c (as small as in
the game) and _d (the walk, then the death, six pictures each, from both sides).
"""
import math
import sys
from pathlib import Path

from PIL import Image

HEX = 130  # how many pixels a hex of the map has on a phone
name, alias = sys.argv[1:3]
here = Path(__file__).resolve().parents[2] / "target/previews"
out = here / "judge"
out.mkdir(exist_ok=True)


def picture(which):
    return Image.open(here / f"{name}_{which}.png").convert("RGB")


picture("front").save(out / f"{alias}_a.png")
game = picture("game")
game.save(out / f"{alias}_b.png")
distance = float(sys.argv[3]) if len(sys.argv) > 3 else 1.75
size = round(HEX * distance * 36 / 60)  # (a lens of 60 on a sensor of 36)
small = game.resize((size, size), Image.LANCZOS)
sheet = Image.new("RGB", (size * 2 + 10, size), "black")
sheet.paste(small, (0, 0))
sheet.paste(picture("front").resize((size, size), Image.LANCZOS), (size + 10, 0))
sheet.save(out / f"{alias}_c.png")
if (here / f"{name}_walk_front_00.png").exists():
    n = 320
    strip = Image.new("RGB", (6 * n, 4 * n))
    for row, which in enumerate(("walk_front", "walk_game", "death_front", "death_game")):
        for i in range(6):
            strip.paste(picture(f"{which}_{i:02}"), (i * n, row * n))
    strip.save(out / f"{alias}_d.png")
