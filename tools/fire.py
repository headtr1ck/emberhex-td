# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "pillow", "scipy"]
# ///
"""Burns gas and films it: `uv run tools/fire.py` writes assets/ui/fire.png.

What makes fire look like fire is how it moves: hot gas rolls up into vortices, burns at its rim, cools
from white over yellow and orange to a dark red, and what isn't burnt is left as soot. So it isn't
painted but computed: a puff of burning fuel in a small flow simulation (two dimensions, vortices kept
alive, as in Fedkiw, Stam and Jensen, "Visual Simulation of Smoke", 2001), seen by its own light and
through its soot. The sheet has eight by sixteen pictures: four puffs, each from its first moment to its last
in 32 pictures. See `Look::Blaze` in crates/game/src/canvas.rs.
"""
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.fft import irfft2, rfft2
from scipy.ndimage import gaussian_filter, map_coordinates, zoom

OUT = Path(__file__).resolve().parents[1] / "assets/ui/fire.png"
N, SIZE, FRAMES = 256, 128, 32
STEPS = 4  # of the simulation, for each picture
ys, xs = np.mgrid[0:N, 0:N].astype(np.float32)
kx, ky = np.fft.rfftfreq(N)[None, :] * 2 * np.pi, np.fft.fftfreq(N)[:, None] * 2 * np.pi
k2 = kx**2 + ky**2
k2[0, 0] = 1


def noise(rng, wide):
    n = gaussian_filter(rng.standard_normal((N, N)), wide, mode="wrap")
    return (n / np.abs(n).max()).astype(np.float32)


def carried(f, u, v):
    """What the flow brings here."""
    return map_coordinates(f, (ys - v, xs - u), order=3, mode="nearest")


def puff(seed):
    rng = np.random.default_rng(seed)
    r = np.hypot(xs - N / 2, ys - N / 2) / N
    ragged = r + 0.045 * noise(rng, 14) + 0.028 * noise(rng, 6)
    ball = np.clip((0.185 - ragged) / 0.040, 0, 1)
    lumps = 0.5 + 0.9 * noise(rng, 8) + 0.6 * noise(rng, 4)
    heat, fuel, soot = ball * (0.75 + 0.3 * noise(rng, 6)), ball * np.clip(lumps, 0.05, 1.3), ball * 0
    # it is stirred from the start
    a, b = noise(rng, 15), noise(rng, 7)
    u = (np.gradient(a, axis=0) * 34 + np.gradient(b, axis=0) * 11).astype(np.float32)
    v = -(np.gradient(a, axis=1) * 34 + np.gradient(b, axis=1) * 11).astype(np.float32)
    film = []
    for step in range(FRAMES * STEPS):
        # it burns where air gets to it: at the rim, and where it is stirred thin
        air = np.clip(1.15 - gaussian_filter(fuel + soot * 0.4, 5), 0.12, 1)
        burning = np.minimum(fuel, 0.020 * air * (0.3 + heat)) * (heat > 0.10)
        fuel = fuel - burning
        heat = np.minimum(heat + burning * 1.55, 1.15)
        soot = soot + burning * 0.75
        # vortices are kept from dying
        curl = np.gradient(v, axis=1) - np.gradient(u, axis=0)
        gy, gx = np.gradient(gaussian_filter(np.abs(curl), 2.0))
        long = np.hypot(gx, gy) + 1e-4
        u += 0.16 * gy / long * curl
        v -= 0.16 * gx / long * curl
        # burning gas expands, and that pushes outwards
        div = np.gradient(u, axis=1) + np.gradient(v, axis=0) - burning * 3.6
        p = rfft2(div) / k2
        u = u + irfft2(1j * kx * p, (N, N)).astype(np.float32)
        v = v + irfft2(1j * ky * p, (N, N)).astype(np.float32)
        u, v = u * 0.990, v * 0.990
        heat, fuel, soot, u, v = (carried(f, u, v) for f in (heat, fuel, soot, u, v))
        heat, fuel, soot = np.clip(heat, 0, 1.2), np.clip(fuel, 0, 1.3), np.clip(soot, 0, 1.3)
        # what is thin loses its heat first
        thin = np.clip(1 - gaussian_filter(heat, 3) * 1.6, 0, 1)
        heat = np.maximum(heat - 0.0030 - 0.010 * heat**3 - 0.0065 * thin, 0)
        soot = np.maximum(soot * 0.994 - 0.0004, 0)
        if step % STEPS == STEPS - 1:
            film.append((heat.copy(), soot.copy()))
    return film


def seen(heat, soot, part):
    """Light and cover of one moment."""
    heat = np.maximum(heat - 0.75 * max(0, part - 0.45), 0)
    # what glows is soot too, so the colour is that of its heat
    stops = np.array([0.00, 0.16, 0.36, 0.58, 0.80, 0.99, 1.15])
    tones = np.array([(0.035, 0.028, 0.026), (0.10, 0.020, 0.010), (0.55, 0.075, 0.008), (0.90, 0.17, 0.012), (1.0, 0.33, 0.030), (1.0, 0.56, 0.10), (1.0, 0.82, 0.38)])
    colour = np.stack([np.interp(heat, stops, tones[:, i]) for i in range(3)], -1)
    glow = np.clip((heat - 0.08) / 0.42, 0, 1) ** 0.8
    dark = np.clip(soot * 1.3, 0, 1) * 0.62
    alpha = 1 - (1 - glow * 0.90) * (1 - dark)
    # fire has no edge: it is thin there, and what is behind shines through
    soft = gaussian_filter(alpha, 8)
    alpha = alpha * np.clip(soft * 1.7 - 0.25, 0, 1) * 0.70 + soft * 0.22
    blurred = np.stack([gaussian_filter(colour[..., i], 3.5) for i in range(3)], -1)
    colour = colour * 0.6 + blurred * 0.4
    # it ends in nothing, and never at the edge of its picture
    alpha *= np.clip((1 - part) / 0.30, 0, 1)
    edge = np.hypot(xs - N / 2, ys - N / 2) / (N / 2)
    alpha *= np.clip((0.97 - edge) / 0.18, 0, 1)
    return np.concatenate([colour, alpha[..., None]], -1)


sheet = np.zeros((SIZE * 16, SIZE * 8, 4), np.float32)
for which, seed in enumerate((5, 23, 41, 77)):
    for i, (heat, soot) in enumerate(puff(seed)):
        picture = seen(heat, soot, i / (FRAMES - 1))
        picture[..., :3] *= picture[..., 3:]
        small = picture.reshape(SIZE, 2, SIZE, 2, 4).mean((1, 3))
        small[..., :3] /= np.maximum(small[..., 3:], 1e-4)
        n = which * FRAMES + i
        y, x = n // 8 * SIZE, n % 8 * SIZE
        sheet[y : y + SIZE, x : x + SIZE] = small
colour = np.clip(sheet[..., :3], 0, 1)
colour = np.where(colour <= 0.0031308, colour * 12.92, 1.055 * np.maximum(colour, 1e-6) ** (1 / 2.4) - 0.055)
sheet[..., :3] = colour
Image.fromarray((np.clip(sheet, 0, 1) * 255 + 0.5).astype(np.uint8)).save(OUT, optimize=True)
print(OUT, OUT.stat().st_size // 1024, "KB")
