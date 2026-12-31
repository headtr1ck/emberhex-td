# /// script
# dependencies = ["pillow", "numpy"]
# ///
"""Draws the small pictures the interface and the effects are made of: `uv run tools/ui.py`."""
import math
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

OUT = Path(__file__).resolve().parents[1] / "assets/ui"
BIG = 4


def hexagon(size, inset, flat_top=True):
    c = size / 2
    r = c - inset
    turn = 0 if flat_top else math.pi / 6
    return [(c + r * math.cos(turn + i * math.pi / 3), c + r * math.sin(turn + i * math.pi / 3)) for i in range(6)]


def save(image, name, size):
    image.resize((size, size), Image.LANCZOS).save(OUT / f"{name}.png")


def shape(name, draw, size=192):
    image = Image.new("RGBA", (size * BIG, size * BIG), (255, 255, 255, 0))
    draw(ImageDraw.Draw(image), size * BIG)
    save(image, name, size)


# the petals of the bloom: a filled hexagon, and its outline
shape("hex", lambda d, s: d.polygon(hexagon(s, 12 * BIG, False), fill=(255, 255, 255, 255)))
shape("hex_line", lambda d, s: d.polygon(hexagon(s, 12 * BIG, False), outline=(255, 255, 255, 255), width=5 * BIG))

W = (255, 255, 255, 255)


def star(d, s):
    c = s / 2
    d.polygon([(c + (0.46 if i % 2 == 0 else 0.20) * s * math.sin(i * math.pi / 5), c * 1.05 - (0.46 if i % 2 == 0 else 0.20) * s * math.cos(i * math.pi / 5)) for i in range(10)], fill=W)


def lines(*paths, width=0.09):
    def draw(d, s):
        for p in paths:
            pts = [(x * s, y * s) for x, y in p]
            d.line(pts, fill=W, width=int(width * s), joint="curve")
            for x, y in (pts[0], pts[-1]):
                r = width * s / 2
                d.ellipse((x - r, y - r, x + r, y + r), fill=W)
    return draw


def lock(d, s):
    d.rounded_rectangle((0.22 * s, 0.46 * s, 0.78 * s, 0.86 * s), 0.06 * s, fill=W)
    d.arc((0.31 * s, 0.14 * s, 0.69 * s, 0.70 * s), 180, 360, fill=W, width=int(0.09 * s))


def ember(d, s):
    d.polygon([(0.5 * s, 0.06 * s), (0.82 * s, 0.40 * s), (0.68 * s, 0.90 * s), (0.32 * s, 0.90 * s), (0.18 * s, 0.40 * s)], fill=W)
    d.line([(0.5 * s, 0.06 * s), (0.5 * s, 0.90 * s)], fill=(255, 255, 255, 90), width=int(0.03 * s))
    d.line([(0.18 * s, 0.40 * s), (0.5 * s, 0.52 * s), (0.82 * s, 0.40 * s)], fill=(0, 0, 0, 70), width=int(0.045 * s))


def shield(d, s):
    d.polygon([(0.5 * s, 0.06 * s), (0.86 * s, 0.20 * s), (0.82 * s, 0.58 * s), (0.5 * s, 0.94 * s), (0.18 * s, 0.58 * s), (0.14 * s, 0.20 * s)], fill=W)


def gear(d, s):
    c = s / 2
    pts = []
    for i in range(32):
        r = (0.44 if (i // 2) % 2 == 0 else 0.33) * s
        a = (i + 0.5) * 2 * math.pi / 32
        pts.append((c + r * math.cos(a), c + r * math.sin(a)))
    d.polygon(pts, fill=W)
    d.ellipse((c - 0.14 * s, c - 0.14 * s, c + 0.14 * s, c + 0.14 * s), fill=(255, 255, 255, 0))


def sight(d, s):
    d.ellipse((0.2 * s, 0.2 * s, 0.8 * s, 0.8 * s), outline=W, width=int(0.07 * s))
    for a, b in (((0.5, 0.06), (0.5, 0.34)), ((0.5, 0.66), (0.5, 0.94)), ((0.06, 0.5), (0.34, 0.5)), ((0.66, 0.5), (0.94, 0.5))):
        d.line([(a[0] * s, a[1] * s), (b[0] * s, b[1] * s)], fill=W, width=int(0.07 * s))


def triangle(*p):
    return lambda d, s: d.polygon([(x * s, y * s) for x, y in p], fill=W)


def bars(d, s):
    for x in (0.26, 0.58):
        d.rounded_rectangle((x * s, 0.18 * s, (x + 0.17) * s, 0.82 * s), 0.03 * s, fill=W)


for name, draw in {
    "star": star,
    "lock": lock,
    "ember": ember,
    "shield": shield,
    "gear": gear,
    "sight": sight,
    "up": lines([(0.2, 0.56), (0.5, 0.26), (0.8, 0.56)], [(0.2, 0.82), (0.5, 0.52), (0.8, 0.82)]),
    "back": lines([(0.62, 0.2), (0.32, 0.5), (0.62, 0.8)]),
    "cross": lines([(0.24, 0.24), (0.76, 0.76)], [(0.76, 0.24), (0.24, 0.76)]),
    "tick": lines([(0.2, 0.54), (0.42, 0.76), (0.82, 0.28)]),
    "sell": lines([(0.5, 0.16), (0.5, 0.62)], [(0.3, 0.44), (0.5, 0.64), (0.7, 0.44)], [(0.2, 0.84), (0.8, 0.84)]),
    "play": triangle((0.28, 0.16), (0.84, 0.5), (0.28, 0.84)),
    "pause": bars,
    "fast": lambda d, s: [triangle((0.12, 0.2), (0.52, 0.5), (0.12, 0.8))(d, s), triangle((0.5, 0.2), (0.9, 0.5), (0.5, 0.8))(d, s)],
    "wave": lines([(0.1, 0.5), (0.28, 0.24), (0.5, 0.76), (0.72, 0.24), (0.9, 0.5)]),
}.items():
    shape(name, draw, 96)

# a soft spot: for sparks, beams and smoke
n = 64
y, x = np.mgrid[0:n, 0:n]
r = np.hypot(x - (n - 1) / 2, y - (n - 1) / 2) / (n / 2)
soft = np.clip(1 - r, 0, 1) ** 1.6
Image.fromarray(np.dstack([np.full((n, n, 3), 255, np.uint8), (soft * 255).astype(np.uint8)])).save(OUT / "soft.png")

# the night sky behind the menus: stars and a violet haze, drawn once
rng = np.random.default_rng(5)
w, h = 540, 1170
haze = np.zeros((h, w))
for scale in (3, 6, 12, 24):
    small = rng.random((scale * 2 + 1, scale + 1))
    haze += np.array(Image.fromarray((small * 255).astype(np.uint8)).resize((w, h), Image.BICUBIC), float) / 255 / scale**0.7
haze = (haze - haze.min()) / (haze.max() - haze.min())
down = np.linspace(0, 1, h)[:, None]
sky = np.stack([10 + 58 * haze**2 * (0.3 + down), 9 + 20 * haze**2 * (0.4 + down), 22 + 78 * haze**1.6 * (0.45 + 0.6 * down)], -1)
image = Image.fromarray(np.clip(sky, 0, 255).astype(np.uint8))
d = ImageDraw.Draw(image)
for _ in range(420):
    px, py, b = rng.integers(0, w), rng.integers(0, h), rng.random() ** 3
    c = int(70 + 180 * b)
    rad = 0.4 + 1.1 * b
    d.ellipse((px - rad, py - rad, px + rad, py + rad), fill=(c, c, min(255, c + 25)))
image.filter(ImageFilter.GaussianBlur(0.4)).save(OUT / "sky.png")


# the ground, once as brightness and once as relief: cracked rock that repeats without a seam
def ground():
    n = 512
    rng = np.random.default_rng(3)

    def cloud(cells):
        grid = rng.random((cells, cells))
        at = np.arange(n) / n * cells
        i = at.astype(int)
        f = at - i
        f = f * f * (3 - 2 * f)
        a = grid[np.ix_(i, i)]
        b = grid[np.ix_(i, (i + 1) % cells)]
        c = grid[np.ix_((i + 1) % cells, i)]
        d = grid[np.ix_((i + 1) % cells, (i + 1) % cells)]
        fx, fy = f[None, :], f[:, None]
        return (a * (1 - fx) + b * fx) * (1 - fy) + (c * (1 - fx) + d * fx) * fy

    rough = sum(cloud(c) * w for c, w in ((4, 0.4), (8, 0.3), (16, 0.2), (32, 0.14), (64, 0.1), (128, 0.07)))
    rough = (rough - rough.min()) / (rough.max() - rough.min())
    # cracks run where two cells of scattered points meet
    points = rng.random((46, 2)) * n
    yy, xx = np.mgrid[0:n, 0:n].astype(float)
    xx += (cloud(16) - 0.5) * 34
    yy += (cloud(16) - 0.5) * 34
    dist = np.stack([np.hypot((xx - px + n / 2) % n - n / 2, (yy - py + n / 2) % n - n / 2) for px, py in points])
    dist.sort(axis=0)
    crack = np.clip((dist[1] - dist[0]) / 5.5, 0, 1)
    crack = 1 - (1 - crack) * np.clip(cloud(8) * 1.9 - 0.45, 0, 1)
    high = rough * 0.55 + crack * 0.45
    bright = np.clip(0.52 + 0.42 * rough + 0.10 * (crack - 1) * 3, 0, 1)
    Image.fromarray((bright * 255).astype(np.uint8)).convert("RGB").save(OUT / "ground.png")
    k = 5.0
    dx = (np.roll(high, -1, 1) - np.roll(high, 1, 1)) * k
    dy = (np.roll(high, -1, 0) - np.roll(high, 1, 0)) * k
    length = np.sqrt(dx * dx + dy * dy + 1)
    normal = np.stack([-dx / length, dy / length, 1 / length], -1) * 0.5 + 0.5
    Image.fromarray((normal * 255).astype(np.uint8)).save(OUT / "ground_relief.png")


ground()
