#!/usr/bin/env -S uv run --script
# /// script
# dependencies = ["numpy", "scipy"]
# ///
"""Cuts pieces of music so that they go round without a seam: `uv run tools/music.py FOLDER [name ...]`.

The pieces were made with Google's Gemini and lie in FOLDER as `menu.mp3` and so on; they are too large
for the repository. Each has two places that sound the same, a whole number of beats apart: what is
between them is kept, and its end fades into what comes before its beginning. Needs ffmpeg.
"""

import pathlib
import subprocess
import sys

import numpy as np
from scipy.signal import correlate

OUT = pathlib.Path(__file__).resolve().parent.parent / "assets/sounds"
RATE = 48000
FADE = 0.4  # seconds
# from where to where, in seconds, and how loud (LUFS)
PIECES = {
    "menu": (47.45, 126.50, -17.0),
    "deep": (32.10, 153.70, -16.0),
    "cold": (35.10, 155.10, -16.5),
    # (it takes a minute to get going, and few bosses live that long)
    "boss_music": (81.35, 154.50, -15.0),
}


def read(path):
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", path, "-ac", "2", "-ar", str(RATE), "-f", "f32le", "-"], capture_output=True, check=True).stdout
    return np.frombuffer(raw, np.float32).reshape(-1, 2).astype(float)


def beats(x):
    """How much begins to sound, every 2 ms."""
    step = RATE // 500
    m = np.diff(x.mean(1), prepend=0.0)
    loud = np.sqrt(np.add.reduceat(m**2, np.arange(0, len(m), step)) + 1e-12)
    rise = np.maximum(np.diff(np.log(np.convolve(loud, np.ones(5) / 5, "same")), prepend=0.0), 0.0)
    return rise - rise.mean()


def cut(x, start, end):
    # the exact end: where the beats round it fall on those round the beginning
    near, slack = int(2.5 * RATE), int(0.06 * RATE)
    a, b = int(start * RATE), int(end * RATE)
    one, two = beats(x[a - near : a + near]), beats(x[b - near - slack : b + near + slack])
    fit = correlate(two, one, "valid")
    b += int(fit.argmax()) * (RATE // 500) - slack
    n = int(FADE * RATE)
    piece = x[a:b].copy()
    t = np.linspace(0.0, np.pi / 2, n)[:, None]
    piece[-n:] = piece[-n:] * np.cos(t) + x[a - n : a] * np.sin(t)
    return piece


def loudness(x):
    said = subprocess.run(["ffmpeg", "-hide_banner", "-nostats", "-f", "f32le", "-ar", str(RATE), "-ac", "2", "-i", "-", "-af", "ebur128", "-f", "null", "-"], input=x.astype(np.float32).tobytes(), capture_output=True, check=True).stderr.decode()
    return float(said.rsplit("I:", 1)[1].split()[0])


def main():
    folder, wanted = pathlib.Path(sys.argv[1]), sys.argv[2:]
    for name, (start, end, loud) in PIECES.items():
        if wanted and name not in wanted:
            continue
        x = cut(read(folder / f"{name}.mp3"), start, end)
        x *= 10 ** ((loud - loudness(x)) / 20)
        top = np.abs(x).max()
        if top > 0.95:
            sys.exit(f"{name} would be too loud: {top:.2f}")
        to = OUT / f"{name}.ogg"
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", "2", "-i", "-", "-map_metadata", "-1", "-c:a", "libvorbis", "-q:a", "4", to], input=x.astype(np.float32).tobytes(), check=True)
        print(f"{name}: {len(x) / RATE:.3f} s, top {top:.2f}, {to.stat().st_size / 1e6:.1f} MB")


main()
