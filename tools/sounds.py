# /// script
# dependencies = ["numpy", "scipy"]
# ///
"""Makes every sound and the music from nothing but sums: `uv run tools/sounds.py` (needs ffmpeg)."""
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
from scipy.io import wavfile
from scipy.signal import butter, sosfilt

OUT = Path(__file__).resolve().parents[1] / "assets/sounds"
RATE = 44100
rng = np.random.default_rng(11)


def t(seconds):
    return np.arange(int(seconds * RATE)) / RATE


def tone(freq, seconds, shape="sine"):
    f = np.broadcast_to(np.asarray(freq, float), t(seconds).shape)
    p = np.cumsum(f) / RATE
    if shape == "sine":
        return np.sin(2 * np.pi * p)
    if shape == "square":
        return np.tanh(4 * np.sin(2 * np.pi * p))
    return 2 * (p % 1) - 1  # saw


def sweep(a, b, seconds, bend=1.0):
    x = np.linspace(0, 1, len(t(seconds))) ** bend
    return a * (b / a) ** x


def noise(seconds, low=None, high=None):
    n = rng.standard_normal(len(t(seconds)))
    return band(n, low, high)


def band(x, low=None, high=None):
    if low:
        x = sosfilt(butter(2, low, "high", fs=RATE, output="sos"), x)
    if high:
        x = sosfilt(butter(2, high, "low", fs=RATE, output="sos"), x)
    return x


def fade(x, attack, decay):
    n = np.arange(len(x)) / RATE
    env = np.minimum(1, n / max(attack, 1e-4)) * np.exp(-n / decay)
    env *= np.minimum(1, (len(x) - np.arange(len(x))) / (0.01 * RATE))
    return x * env


def mix(*parts):
    out = np.zeros(max(int(at * RATE) + len(x) for at, x in parts))
    for at, x in parts:
        i = int(at * RATE)
        out[i : i + len(x)] += x
    return out


def room(x, seconds=0.5, wet=0.25):
    tail = fade(noise(seconds, 300, 5000), 0.002, seconds / 4)
    n = len(x) + len(tail)
    w = np.fft.irfft(np.fft.rfft(x, n) * np.fft.rfft(tail, n), n)
    w *= np.abs(x).max() / (np.abs(w).max() + 1e-9)
    return np.pad(x, (0, len(tail))) * (1 - wet) + w * wet


def save(name, x, loud=0.7, quality=3):
    x = x / (np.abs(x).max() + 1e-9) * loud
    with tempfile.NamedTemporaryFile(suffix=".wav") as f:
        wavfile.write(f.name, RATE, (x * 32767).astype(np.int16))
        subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", f.name, "-c:a", "libvorbis", "-q:a", str(quality), str(OUT / f"{name}.ogg")], check=True)


def effects():
    save("tap", fade(tone(sweep(900, 1300, 0.06), 0.06), 0.002, 0.02), 0.35)
    save("open", mix((0, fade(tone(sweep(300, 900, 0.16), 0.16), 0.01, 0.06)), (0.05, fade(tone(1350, 0.14), 0.005, 0.04) * 0.5)), 0.4)
    save("refuse", mix((0, fade(tone(170, 0.11, "square"), 0.003, 0.05)), (0.1, fade(tone(130, 0.16, "square"), 0.003, 0.07))), 0.35)
    save("build", room(mix((0, fade(noise(0.25, 80, 900), 0.002, 0.05) * 1.3), (0, fade(tone(sweep(140, 60, 0.3), 0.3), 0.002, 0.09) * 1.6), (0.12, fade(tone(sweep(420, 840, 0.2), 0.2, "saw"), 0.02, 0.07) * 0.25), (0.26, fade(tone(1260, 0.25), 0.004, 0.08) * 0.4))), 0.6)
    save("upgrade", room(mix(*[(i * 0.07, fade(tone(f, 0.4) + 0.3 * tone(f * 2, 0.4), 0.004, 0.11)) for i, f in enumerate((440, 554, 659, 880))])), 0.5)
    save("sell", room(mix(*[(i * 0.06, fade(tone(f, 0.25), 0.004, 0.07)) for i, f in enumerate((880, 660, 440))], (0.05, fade(noise(0.3, 400, 3000), 0.01, 0.08) * 0.4))), 0.45)
    save("pulse", fade(tone(sweep(1500, 320, 0.11, 0.6), 0.11, "saw"), 0.001, 0.03) + 0.5 * fade(noise(0.11, 1500), 0.001, 0.012), 0.3)
    save("mortar", room(fade(tone(sweep(190, 55, 0.35, 0.5), 0.35), 0.002, 0.09) * 1.5 + fade(noise(0.35, 60, 700), 0.001, 0.05)), 0.55)
    save("burst", room(fade(noise(0.6, 40, 1400), 0.001, 0.13) + 1.2 * fade(tone(sweep(110, 34, 0.6, 0.6), 0.6), 0.001, 0.15)), 0.6)
    save("burst_big", room(fade(noise(1.2, 30, 900), 0.002, 0.3) + 1.6 * fade(tone(sweep(85, 24, 1.2, 0.6), 1.2), 0.001, 0.35), 1.0, 0.35), 0.8)
    save("flak", fade(noise(0.18, 300, 4000), 0.001, 0.035) + fade(tone(sweep(300, 90, 0.18), 0.18), 0.001, 0.04), 0.4)
    save("rail", room(mix((0, fade(tone(sweep(4200, 180, 0.35, 0.35), 0.35, "saw"), 0.001, 0.07)), (0, fade(noise(0.4, 900), 0.001, 0.06)), (0, 1.4 * fade(tone(sweep(150, 45, 0.4), 0.4), 0.001, 0.11))), 0.8, 0.35), 0.6)
    crackle = noise(0.32, 1200) * (rng.random(len(t(0.32))) > 0.93).astype(float)
    save("tesla", fade(band(crackle, 700) * 5 + 0.5 * tone(110 + 40 * np.sign(np.sin(2 * np.pi * 47 * t(0.32))), 0.32, "saw"), 0.001, 0.09), 0.42)
    save("rocket", fade(noise(0.7, 250, 2600) * np.linspace(0.5, 1, len(t(0.7))), 0.03, 0.22), 0.38)
    save("glob", fade(tone(sweep(420, 120, 0.22) * (1 + 0.15 * np.sin(2 * np.pi * 26 * t(0.22))), 0.22), 0.004, 0.08) + 0.4 * fade(noise(0.22, 200, 1200), 0.005, 0.06), 0.4)
    save("freeze", room(mix(*[(rng.random() * 0.16, fade(tone(f, 0.5), 0.002, 0.12) * 0.5) for f in rng.uniform(1800, 5200, 14)], (0, fade(noise(0.5, 2500), 0.01, 0.14) * 0.5)), 0.7, 0.4), 0.42)
    save("lay", mix((0, fade(tone(sweep(700, 420, 0.08), 0.08), 0.002, 0.03)), (0.09, fade(tone(980, 0.07), 0.002, 0.025))), 0.25)
    save("drone", fade(tone(sweep(2300, 900, 0.07), 0.07, "square"), 0.001, 0.02), 0.2)
    save("beam", fade(tone(220 + 6 * np.sin(2 * np.pi * 9 * t(0.6)), 0.6, "saw") * 0.4 + tone(442, 0.6) * 0.5 + noise(0.6, 3000) * 0.1, 0.05, 0.4), 0.22)
    save("flame", fade(noise(0.7, 120, 1500) * (1 + 0.5 * np.sin(2 * np.pi * 11 * t(0.7) + 2 * np.sin(2 * np.pi * 3 * t(0.7)))), 0.06, 0.4), 0.3)
    save("die", fade(noise(0.22, 250, 2200) * (1 + np.sin(2 * np.pi * 60 * t(0.22))), 0.002, 0.05) + 0.7 * fade(tone(sweep(520, 130, 0.22), 0.22, "saw"), 0.003, 0.05), 0.32)
    save("die_big", room(fade(noise(1.3, 40, 900) * (1 + np.sin(2 * np.pi * 23 * t(1.3))), 0.01, 0.35) + 0.9 * fade(tone(sweep(160, 38, 1.3) * (1 + 0.08 * np.sin(2 * np.pi * 17 * t(1.3))), 1.3, "saw"), 0.02, 0.4), 1.0, 0.35), 0.75)
    save("leak", mix((0, fade(tone(620, 0.2, "square"), 0.004, 0.12)), (0.2, fade(tone(465, 0.3, "square"), 0.004, 0.16)), (0, 1.3 * fade(tone(sweep(90, 40, 0.5), 0.5), 0.002, 0.16))), 0.5)
    save("horn", room(fade(sum(tone(f, 1.1, "saw") for f in (110, 110.7, 165, 220.9)), 0.12, 0.6), 1.0, 0.4), 0.45)
    growl = tone(sweep(70, 42, 2.0) * (1 + 0.18 * np.sin(2 * np.pi * 21 * t(2.0)) + 0.1 * band(rng.standard_normal(len(t(2.0))), None, 30)), 2.0, "saw")
    save("boss", room(fade(band(growl, None, 1200) + 0.5 * noise(2.0, 80, 600), 0.2, 0.9), 1.4, 0.45), 0.8)
    save("stamp", room(1.6 * fade(tone(sweep(75, 22, 0.9, 0.5), 0.9), 0.001, 0.25) + fade(noise(0.9, 30, 500), 0.001, 0.16), 1.0, 0.3), 0.8)
    save("lance_call", room(fade(tone(sweep(2400, 700, 0.6), 0.6) * 0.5 + tone(sweep(1200, 350, 0.6), 0.6) * 0.5, 0.05, 0.5), 0.8, 0.4), 0.4)
    save("lance", room(mix((0, fade(tone(sweep(3200, 90, 0.7, 0.3), 0.7, "saw"), 0.001, 0.12)), (0, 1.8 * fade(tone(sweep(95, 26, 1.4, 0.5), 1.4), 0.001, 0.4)), (0, fade(noise(1.2, 40, 2600), 0.001, 0.28))), 1.3, 0.4), 0.85)
    save("stasis", room(mix((0, fade(tone(sweep(1900, 240, 0.7, 0.5), 0.7), 0.004, 0.25)), *[(rng.random() * 0.35, fade(tone(f, 0.8), 0.002, 0.2) * 0.3) for f in rng.uniform(1500, 4800, 16)], (0, fade(noise(0.8, 2500), 0.02, 0.2) * 0.35)), 1.0, 0.45), 0.5)
    save("surge", room(mix((0, fade(tone(sweep(60, 240, 0.9, 1.6), 0.9, "saw"), 0.25, 0.7)), (0.75, 1.3 * fade(tone(sweep(190, 60, 0.8, 0.5), 0.8), 0.002, 0.25)), (0.75, fade(noise(0.6, 300, 4000), 0.002, 0.12) * 0.7)), 1.0, 0.35), 0.65)
    save("aegis", room(mix(*[(i * 0.05, fade(tone(f, 1.3) + 0.3 * tone(f * 2.01, 1.3), 0.06, 0.45)) for i, f in enumerate((196, 294, 392, 587))]), 1.0, 0.4), 0.5)
    save("ward", room(fade(tone(sweep(900, 260, 0.3), 0.3, "square") * 0.4 + noise(0.3, 1200), 0.001, 0.07), 0.6, 0.35), 0.4)
    save("win", room(mix(*[(i * 0.14, fade(tone(f, 1.2) + 0.4 * tone(f * 2, 1.2) + 0.2 * tone(f, 1.2, "saw"), 0.01, 0.4)) for i, f in enumerate((392, 494, 587, 784, 988))]), 1.2, 0.35), 0.6)
    save("lose", room(mix(*[(i * 0.28, fade(tone(f, 1.6) + 0.3 * tone(f * 1.005, 1.6, "saw"), 0.03, 0.6)) for i, f in enumerate((330, 294, 247, 165))]), 1.4, 0.4), 0.55)


def pad(chord, seconds, bright=900):
    x = np.zeros(len(t(seconds)))
    for f in chord:
        for off in (-0.35, 0.0, 0.4):
            x += tone(f + off, seconds, "saw") * 0.3
    env = np.minimum(1, t(seconds) / 1.4) * np.minimum(1, (seconds - t(seconds)) / 1.4)
    return band(x, 90, bright) * env


def note(n):
    return 440 * 2 ** ((n - 69) / 12)


def around(x, length):
    """Folds what rings past the end back to the start, so that it repeats without a gap."""
    n = int(length * RATE)
    out = x[:n].copy()
    rest = x[n:]
    out[: len(rest)] += rest
    return out


def music(name, bpm, chords, bars_each, drive, bright, loud):
    beat = 60 / bpm
    bar = 4 * beat
    parts = []
    for c, chord in enumerate(chords):
        at = c * bars_each * bar
        parts.append((at, pad([note(n) for n in chord], bars_each * bar + 1.4, bright) * 0.5))
        root = note(chord[0] - 12)
        steps = bars_each * 8
        for s in range(steps):
            when = at + s * beat / 2
            if drive > 0 and (s % 8 in (0, 3, 6) or (drive > 1 and s % 2 == 1)):
                parts.append((when, fade(band(tone(root, 0.32, "saw"), None, 420), 0.004, 0.13) * 1.5))
            scale = [chord[0] + 12, chord[1] + 12, chord[2] + 12, chord[1] + 24, chord[2] + 12, chord[0] + 24]
            if (s * 5 + c * 3) % 8 < (3 if drive == 0 else 5):
                parts.append((when, fade(tone(note(scale[(s * 7 + c) % 6]), 0.7), 0.006, 0.18) * (0.28 if s % 4 else 0.4)))
            if drive > 0 and s % 2 == 0 and (drive > 1 or s % 4 == 0):
                parts.append((when, fade(tone(sweep(125, 42, 0.25, 0.5), 0.25), 0.001, 0.07) * 1.7))
            if drive > 0 and s % 4 == 2:
                parts.append((when, fade(noise(0.16, 900, 6000), 0.001, 0.045) * 0.42))
            if drive > 1 or (drive > 0 and s % 2 == 1):
                parts.append((when, fade(noise(0.05, 6000), 0.001, 0.014) * 0.22))
    whole = len(chords) * bars_each * bar
    x = mix(*parts)
    echo = np.zeros(len(x) + int(1.5 * beat * RATE))
    echo[: len(x)] += x
    d = int(0.75 * beat * RATE)
    echo[d : d + len(x)] += 0.22 * band(x, 500)
    save(name, around(np.concatenate([echo, np.zeros(max(0, int(whole * RATE) - len(echo)))]), whole), loud, 2)


def songs():
    minor = [[45, 52, 60], [41, 48, 57], [48, 55, 64], [43, 50, 59]]
    dark = [[45, 52, 60], [46, 53, 62], [45, 52, 60], [41, 48, 56]]
    music("menu", 72, minor + [[41, 48, 57], [38, 45, 53], [40, 47, 56], [40, 47, 56]], 2, 0, 800, 0.55)
    music("field", 96, minor + minor + [[38, 45, 53], [41, 48, 57], [43, 50, 59], [40, 47, 56]], 2, 1, 1000, 0.5)
    music("deep", 104, dark + [[43, 50, 58], [41, 48, 56], [38, 45, 53], [40, 47, 56]] + dark, 2, 1, 750, 0.5)
    music("boss_music", 132, dark + dark + [[38, 45, 53], [40, 47, 56]], 2, 2, 1300, 0.55)


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    effects()
    songs()
