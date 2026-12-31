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


def lance(d, s):
    # a ray from above, and where it hits
    d.polygon([(0.43 * s, 0.04 * s), (0.57 * s, 0.04 * s), (0.60 * s, 0.66 * s), (0.40 * s, 0.66 * s)], fill=W)
    d.arc((0.10 * s, 0.50 * s, 0.90 * s, 0.94 * s), 0, 360, fill=W, width=int(0.07 * s))
    for a in (200, 235, 305, 340):
        x, y = math.cos(math.radians(a)), math.sin(math.radians(a))
        d.line([(0.5 * s + 0.20 * s * x, 0.66 * s + 0.20 * s * y), (0.5 * s + 0.40 * s * x, 0.66 * s + 0.40 * s * y)], fill=W, width=int(0.06 * s))


def stasis(d, s):
    c = s / 2
    for i in range(3):
        x, y = math.cos(math.radians(90 + 60 * i)), math.sin(math.radians(90 + 60 * i))
        d.line([(c - 0.44 * s * x, c - 0.44 * s * y), (c + 0.44 * s * x, c + 0.44 * s * y)], fill=W, width=int(0.075 * s))
        for side in (-1, 1):
            for turn in (-50, 50):
                a = math.radians(90 + 60 * i + turn)
                p = (c + side * 0.25 * s * x, c + side * 0.25 * s * y)
                d.line([p, (p[0] + side * 0.17 * s * math.cos(a), p[1] + side * 0.17 * s * math.sin(a))], fill=W, width=int(0.06 * s))


def surge(d, s):
    d.polygon([(x * s, y * s) for x, y in ((0.60, 0.03), (0.20, 0.56), (0.45, 0.56), (0.36, 0.97), (0.80, 0.40), (0.54, 0.40))], fill=W)


def aegis(d, s):
    d.pieslice((0.08 * s, 0.14 * s, 0.92 * s, 0.98 * s), 180, 360, fill=(255, 255, 255, 95))
    d.arc((0.08 * s, 0.14 * s, 0.92 * s, 0.98 * s), 180, 360, fill=W, width=int(0.08 * s))
    d.line([(0.04 * s, 0.57 * s), (0.96 * s, 0.57 * s)], fill=W, width=int(0.07 * s))
    d.polygon(hexagon(s, 0.36 * s), fill=W)
    d.rectangle((0.30 * s, 0.70 * s, 0.70 * s, 0.80 * s), fill=W)


def cinder(d, s):
    # a burnt-out ember: the same crystal, broken in two
    d.polygon([(x * s, y * s) for x, y in ((0.46, 0.06), (0.16, 0.42), (0.30, 0.92), (0.44, 0.92), (0.34, 0.60), (0.50, 0.42))], fill=W)
    d.polygon([(x * s, y * s) for x, y in ((0.60, 0.10), (0.86, 0.42), (0.72, 0.92), (0.56, 0.92), (0.47, 0.62), (0.63, 0.44))], fill=(255, 255, 255, 215))


def map_(d, s):
    for i, (x0, x1) in enumerate(((0.08, 0.36), (0.36, 0.64), (0.64, 0.92))):
        a, b = (0.12, 0.24) if i % 2 == 0 else (0.24, 0.12)
        d.polygon([(x0 * s, a * s), (x1 * s, b * s), (x1 * s, (b + 0.64) * s), (x0 * s, (a + 0.64) * s)], fill=(255, 255, 255, 255 if i % 2 == 0 else 175))


def wrench(d, s):
    d.line([(0.26 * s, 0.76 * s), (0.64 * s, 0.38 * s)], fill=W, width=int(0.17 * s))
    d.ellipse((0.13 * s, 0.63 * s, 0.39 * s, 0.89 * s), fill=W)
    d.ellipse((0.47 * s, 0.07 * s, 0.93 * s, 0.53 * s), fill=W)
    d.polygon([(0.66 * s, 0.30 * s), (0.80 * s, 0.00 * s), (1.00 * s, 0.00 * s), (1.00 * s, 0.22 * s), (0.72 * s, 0.36 * s)], fill=(255, 255, 255, 0))
    d.ellipse((0.21 * s, 0.71 * s, 0.31 * s, 0.81 * s), fill=(255, 255, 255, 0))


def book(d, s):
    d.polygon([(0.48 * s, 0.24 * s), (0.30 * s, 0.14 * s), (0.06 * s, 0.16 * s), (0.06 * s, 0.76 * s), (0.30 * s, 0.75 * s), (0.48 * s, 0.86 * s)], fill=W)
    d.polygon([(0.52 * s, 0.24 * s), (0.70 * s, 0.14 * s), (0.94 * s, 0.16 * s), (0.94 * s, 0.76 * s), (0.70 * s, 0.75 * s), (0.52 * s, 0.86 * s)], fill=(255, 255, 255, 190))


CLEAR = (255, 255, 255, 0)
HALF = (255, 255, 255, 120)


def poly(d, s, points, fill=W):
    d.polygon([(x * s, y * s) for x, y in points], fill=fill)


def oval(d, s, x, y, rx, ry, fill=W):
    d.ellipse(((x - rx) * s, (y - ry) * s, (x + rx) * s, (y + ry) * s), fill=fill)


# those who talk: heads and shoulders, cut out like badges
def shoulders(d, s, fill=W):
    poly(d, s, [(0.06, 0.98), (0.12, 0.80), (0.34, 0.70), (0.66, 0.70), (0.88, 0.80), (0.94, 0.98)], fill)


def captain(d, s):
    shoulders(d, s)
    for x in (0.20, 0.80):
        for y in (0.83, 0.90):
            d.line([((x - 0.06) * s, y * s), ((x + 0.06) * s, y * s)], fill=CLEAR, width=int(0.03 * s))
    oval(d, s, 0.5, 0.46, 0.17, 0.22)
    poly(d, s, [(0.42, 0.62), (0.58, 0.62), (0.58, 0.76), (0.5, 0.82), (0.42, 0.76)])
    d.line([(0.28 * s, 0.34 * s), (0.72 * s, 0.34 * s)], fill=CLEAR, width=int(0.035 * s))
    poly(d, s, [(0.24, 0.31), (0.20, 0.18), (0.36, 0.08), (0.64, 0.08), (0.80, 0.18), (0.76, 0.31)])
    poly(d, s, [(0.5, 0.12), (0.56, 0.19), (0.5, 0.26), (0.44, 0.19)], CLEAR)


def engineer(d, s):
    shoulders(d, s)
    oval(d, s, 0.5, 0.42, 0.20, 0.25)
    d.rectangle((0.24 * s, 0.33 * s, 0.76 * s, 0.38 * s), fill=CLEAR)
    d.rectangle((0.22 * s, 0.345 * s, 0.78 * s, 0.40 * s), fill=W)
    for x in (0.39, 0.61):
        oval(d, s, x, 0.40, 0.115, 0.105, CLEAR)
        oval(d, s, x, 0.40, 0.085, 0.075)
    poly(d, s, [(0.40, 0.18), (0.34, 0.06), (0.47, 0.14), (0.52, 0.03), (0.57, 0.14), (0.68, 0.08), (0.61, 0.20)])
    poly(d, s, [(0.42, 0.62), (0.58, 0.62), (0.58, 0.74), (0.42, 0.74)])
    d.line([(0.36 * s, 0.74 * s), (0.36 * s, 0.98 * s)], fill=CLEAR, width=int(0.035 * s))
    d.line([(0.64 * s, 0.74 * s), (0.64 * s, 0.98 * s)], fill=CLEAR, width=int(0.035 * s))


def biologist(d, s):
    shoulders(d, s)
    oval(d, s, 0.5, 0.20, 0.13, 0.12)
    oval(d, s, 0.5, 0.42, 0.19, 0.23)
    d.line([(0.32 * s, 0.31 * s), (0.68 * s, 0.31 * s)], fill=CLEAR, width=int(0.03 * s))
    for x in (0.41, 0.59):
        d.ellipse(((x - 0.075) * s, 0.36 * s, (x + 0.075) * s, 0.51 * s), outline=CLEAR, width=int(0.028 * s))
    poly(d, s, [(0.42, 0.60), (0.58, 0.60), (0.58, 0.74), (0.42, 0.74)])
    poly(d, s, [(0.42, 0.72), (0.58, 0.72), (0.5, 0.92)], CLEAR)
    d.line([(0.5 * s, 0.92 * s), (0.5 * s, 0.99 * s)], fill=CLEAR, width=int(0.03 * s))


def tally(d, s):
    d.polygon(hexagon(s, 0.05 * s, False), fill=W)
    d.polygon(hexagon(s, 0.13 * s, False), fill=CLEAR)
    d.polygon(hexagon(s, 0.17 * s, False), fill=HALF)
    for i in range(4):
        x = 0.33 + 0.105 * i
        d.line([(x * s, 0.33 * s), (x * s, 0.67 * s)], fill=W, width=int(0.05 * s))
    d.line([(0.25 * s, 0.61 * s), (0.75 * s, 0.39 * s)], fill=W, width=int(0.05 * s))


def hive(d, s):
    poly(d, s, [(0.5, 0.96), (0.22, 0.66), (0.14, 0.34), (0.30, 0.44), (0.26, 0.10), (0.42, 0.34), (0.5, 0.24), (0.58, 0.34), (0.74, 0.10), (0.70, 0.44), (0.86, 0.34), (0.78, 0.66)])
    for x, y, r in ((0.37, 0.56, 0.055), (0.63, 0.56, 0.055), (0.43, 0.68, 0.035), (0.57, 0.68, 0.035), (0.31, 0.47, 0.028), (0.69, 0.47, 0.028)):
        oval(d, s, x, y, r, r, CLEAR)


def hollow(d, s):
    for i in range(12):
        a = i * math.pi / 6
        long = 0.47 if i % 2 == 0 else 0.36
        poly(d, s, [(0.5 + 0.24 * math.cos(a - 0.2), 0.5 + 0.24 * math.sin(a - 0.2)), (0.5 + long * math.cos(a), 0.5 + long * math.sin(a)), (0.5 + 0.24 * math.cos(a + 0.2), 0.5 + 0.24 * math.sin(a + 0.2))])
    oval(d, s, 0.5, 0.5, 0.27, 0.27)
    oval(d, s, 0.5, 0.5, 0.20, 0.20, CLEAR)
    oval(d, s, 0.5, 0.5, 0.05, 0.12)


for name, draw in {
    "who_captain": captain,
    "who_engineer": engineer,
    "who_biologist": biologist,
    "who_tally": tally,
    "who_hive": hive,
    "who_hollow": hollow,
    "lance": lance,
    "stasis": stasis,
    "surge": surge,
    "aegis": aegis,
    "cinder": cinder,
    "map": map_,
    "wrench": wrench,
    "book": book,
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



# what effects are drawn with, on one sheet of four by two: see `Look` in crates/game/src/canvas.rs
def effects():
    n = 256
    rng = np.random.default_rng(11)
    y, x = np.mgrid[0:n, 0:n]
    x, y = (x - (n - 1) / 2) / (n / 2), (y - (n - 1) / 2) / (n / 2)
    r, a = np.hypot(x, y), np.arctan2(y, x)

    def noise(*cells):
        all = np.zeros((n, n))
        for c in cells:
            grid = (rng.random((c + 3, c + 3)) * 255).astype(np.uint8)
            all += np.array(Image.fromarray(grid).resize((n, n), Image.BICUBIC), float) / 255 / c**0.75
        return (all - all.min()) / (all.max() - all.min())

    def cell(alpha, bright=1.0):
        # nothing touches the edge, or it would show in the neighbour
        alpha = np.clip(alpha, 0, 1) * np.clip((1 - np.maximum(abs(x), abs(y))) * 24, 0, 1)
        bright = np.broadcast_to(np.clip(bright, 0, 1), (n, n))
        return np.dstack([bright * 255] * 3 + [alpha * 255]).astype(np.uint8)

    def smoothly(low, high, v):
        t = np.clip((v - low) / (high - low), 0, 1)
        return t * t * (3 - 2 * t)

    def blurred(v, by):
        return np.array(Image.fromarray((np.clip(v, 0, 1) * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(by)), float) / 255

    def billow():
        """A cloud of round lumps that run into each other, lit from above on the left."""
        high = np.zeros((n, n))
        for _ in range(22):
            way, far, big = rng.random() * 2 * math.pi, rng.random() ** 0.6 * 0.50, 0.20 + 0.16 * rng.random()
            dx, dy = (x - far * math.cos(way)) / big, (y - far * math.sin(way)) / big
            high += np.exp(-(dx * dx + dy * dy) * 1.6) * 0.34
        high = blurred(1 - np.exp(-high * 1.5), 3) + (noise(5, 10, 20, 40) - 0.5) * 0.42
        soft = blurred(high, 4)
        dy, dx = np.gradient(soft, 2 / n)
        light = 0.70 + 0.09 * np.clip(-(-0.5 * dx - 0.85 * dy), -3, 3)
        return cell(smoothly(0.10, 0.95, high) * np.clip((1 - r) * 3, 0, 1), light)

    soft = cell(np.clip(1 - r, 0, 1) ** 1.6)
    smoke = [billow(), billow()]
    curl = noise(4, 8, 16, 32)
    flame = smoothly(0.10, 0.60, (1 - r) * 1.0 + (curl - 0.5) * 0.95) * np.clip((1 - r) * 5, 0, 1)
    veins = 1 - np.abs(noise(5, 10, 20) - 0.5) * 2
    fire = cell(flame, 0.42 + 0.42 * smoothly(0.35, 1.0, veins) + 0.45 * np.clip(0.55 - r, 0, 1))
    ray = np.exp(-np.abs(x) * 26) * np.clip(1 - abs(y), 0, 1) ** 2 + np.exp(-np.abs(y) * 26) * np.clip(1 - abs(x), 0, 1) ** 2
    star = cell(ray + np.clip(1 - r * 2.6, 0, 1) ** 1.5)

    # a splinter with three faces, each lit its own way
    image = Image.new("RGBA", (n * 2, n * 2), (255, 255, 255, 0))
    d = ImageDraw.Draw(image)
    p = lambda u, v: ((0.5 + u) * n * 2, (0.5 + v) * n * 2)
    d.polygon([p(-0.10, -0.42), p(0.24, -0.02), p(0.02, 0.06)], fill=(255, 255, 255, 255))
    d.polygon([p(-0.10, -0.42), p(0.02, 0.06), p(-0.26, 0.14)], fill=(170, 170, 170, 255))
    d.polygon([p(-0.26, 0.14), p(0.02, 0.06), p(0.06, 0.40)], fill=(80, 80, 80, 255))
    d.polygon([p(0.02, 0.06), p(0.24, -0.02), p(0.06, 0.40)], fill=(125, 125, 125, 255))
    shard = np.array(image.resize((n, n), Image.LANCZOS))

    # a splash: a pool with arms, and drops beyond them
    edge = 0.46 + 0.09 * np.sin(a * 3 + 0.7) + 0.06 * np.sin(a * 5 + 2.0) + 0.05 * np.sin(a * 8 + 4.0)
    wet = smoothly(0.03, -0.03, r - edge)
    for _ in range(26):
        way, far, big = rng.random() * 2 * math.pi, 0.5 + 0.4 * rng.random(), 0.012 + 0.045 * rng.random() ** 2
        wet = np.maximum(wet, smoothly(0.02, -0.02, np.hypot(x - far * math.cos(way), y - far * math.sin(way)) - big))
    shine = np.clip(1 - np.hypot(x + 0.16, y + 0.20) / 0.20, 0, 1) ** 0.7 + 0.35 * smoothly(-0.10, -0.02, r - edge)
    splash = cell(wet, 0.50 + 0.15 * noise(6, 12) + 0.5 * shine)

    # soot: burnt in the middle, thrown outwards in streaks
    streaks = np.interp(a, np.linspace(-math.pi, math.pi, 73), np.append(s := rng.random(72), s[0]))
    soot = cell(np.clip(1.15 - r / (0.55 + 0.42 * streaks), 0, 1) ** 0.8 * (0.7 + 0.4 * noise(8, 16, 32)))

    sheet = np.vstack([np.hstack([soft, smoke[0], smoke[1], fire]), np.hstack([star, shard, splash, soot])])
    Image.fromarray(sheet).save(OUT / "effects.png")


effects()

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
